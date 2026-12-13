//! Phase C: session/MCP/CLI surface for the web pack
//! (`rm-web::pack_*`, domain F). Existing `web_capabilities` /
//! `web_bundle_plan` / `web_embed_code` are not re-claimed;
//! these surface the pack layer: backend tier selection from a
//! caller-supplied probe, ABI negotiation, embed/cache policy,
//! and a web quality apply plan. Tier honesty (D30): selecting
//! a WebGPU tier from probe flags is not WebGPU proof — CI
//! browser proof remains WebGL2/SwiftShader.

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_bool, opt_str, opt_u64, req_str, spec_for,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;
use rm_web::pack_api::{negotiate_abi, valid_id};
use rm_web::pack_capability::{select_tier, CapabilityProbe};
use rm_web::pack_embed::{allow_attribute, cache_control, redact_url};
use rm_web::pack_player::meets_wcag_aa;

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "web_pack_tier_inspect", pack: "web", category: "web",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Select web backend tier + fallback chain from caller-supplied probe flags (wasm/webgpu/webgl2/canvas2d/workers); selection is not WebGPU proof",
        cli: &["web-pack-tier", "inspect"],
        args: &[
            arg("wasm", ArgKind::Bool, false, "WASM available"),
            arg("webgpu", ArgKind::Bool, false, "WebGPU adapter available"),
            arg("webgl2", ArgKind::Bool, false, "WebGL2 context available"),
            arg("canvas2d", ArgKind::Bool, false, "Canvas2D available"),
            arg("workers", ArgKind::Bool, false, "Web workers available"),
            arg("hardware_concurrency", ArgKind::UInt, false, "Logical cores"),
        ],
    },
    PackSpec {
        name: "web_pack_abi_inspect", pack: "web", category: "web",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Negotiate WASM ABI version between host and core version lists; no common version is an explicit failure",
        cli: &["web-pack-abi", "inspect"],
        args: &[
            arg("host_versions", ArgKind::Arr, true, "Host-supported ABI versions"),
            arg("core_versions", ArgKind::Arr, true, "Core-supported ABI versions"),
        ],
    },
    PackSpec {
        name: "web_pack_embed_inspect", pack: "web", category: "web",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Embed policy for a bundle URL: iframe allow attribute, cache-control for a path, redacted URL, caption contrast check",
        cli: &["web-pack-embed", "inspect"],
        args: &[
            arg("url", ArgKind::Str, true, "Deployed bundle URL"),
            arg("path", ArgKind::Str, false, "Asset path for cache policy"),
            arg("fingerprinted", ArgKind::Bool, false, "Path carries a content fingerprint"),
            arg("fullscreen", ArgKind::Bool, false, "Allow fullscreen"),
            arg("autoplay", ArgKind::Bool, false, "Allow autoplay"),
        ],
    },
    PackSpec {
        name: "web_pack_quality_apply", pack: "web", category: "web",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: None,
        description: "Set web player quality tier for a bundle (effect plan: set_web_quality); bundle id validated, tier from low|medium|high|auto",
        cli: &["web-pack-quality", "apply"],
        args: &[
            arg("bundle_id", ArgKind::Str, true, "Web bundle identifier"),
            arg("quality", ArgKind::Str, true, "low|medium|high|auto"),
        ],
    },
];

fn version_list(args: &Value, key: &str) -> SessionResult<Vec<u32>> {
    let items = args
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| invalid(format!("{key} must be an array of versions")))?;
    items
        .iter()
        .map(|v| {
            v.as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| invalid(format!("{key} entries must be unsigned integers")))
        })
        .collect()
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("web", SPECS, name))?;
    match name {
        "web_pack_tier_inspect" => {
            spec.check_args(args)?;
            let probe = CapabilityProbe {
                wasm: opt_bool(args, "wasm", false),
                webgpu_adapter: opt_bool(args, "webgpu", false),
                webgl2_context: opt_bool(args, "webgl2", false),
                canvas2d: opt_bool(args, "canvas2d", false),
                web_worker: opt_bool(args, "workers", false),
                hardware_concurrency: opt_u64(args, "hardware_concurrency")
                    .unwrap_or(1)
                    .clamp(1, 1024) as u32,
                ..CapabilityProbe::default()
            };
            let decision = select_tier(&probe);
            Ok(inspect_envelope(
                spec,
                json!({
                    "tier": format!("{:?}", decision.tier),
                    "reasons": decision.reasons,
                    "fallback_chain": decision.fallback_chain.iter()
                        .map(|t| format!("{t:?}")).collect::<Vec<_>>(),
                    "webgpu_proof": false,
                }),
            ))
        }
        "web_pack_abi_inspect" => {
            spec.check_args(args)?;
            let host = version_list(args, "host_versions")?;
            let core = version_list(args, "core_versions")?;
            let report = match negotiate_abi(&host, &core) {
                Ok(version) => json!({"ok": true, "abi_version": version}),
                Err(reason) => json!({"ok": false, "reason": reason}),
            };
            Ok(inspect_envelope(spec, report))
        }
        "web_pack_embed_inspect" => {
            spec.check_args(args)?;
            let url = req_str(args, "url")?;
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err(invalid("url must be http(s)"));
            }
            let path = opt_str(args, "path").unwrap_or("/index.html");
            Ok(inspect_envelope(
                spec,
                json!({
                    "allow": allow_attribute(
                        opt_bool(args, "fullscreen", false),
                        opt_bool(args, "autoplay", false),
                        false,
                        false,
                    ),
                    "cache_control": cache_control(
                        path, opt_bool(args, "fingerprinted", false)),
                    "redacted_url": redact_url(url),
                    "caption_contrast_aa": meets_wcag_aa((255, 255, 255), (0, 0, 0), false),
                }),
            ))
        }
        "web_pack_quality_apply" => {
            let dry_run = spec.check_apply(args)?;
            let bundle_id = req_str(args, "bundle_id")?;
            if !valid_id(bundle_id) {
                return Err(invalid(format!("invalid bundle_id '{bundle_id}'")));
            }
            let quality = req_str(args, "quality")?;
            if !matches!(quality, "low" | "medium" | "high" | "auto") {
                return Err(
                    invalid(format!("unknown quality '{quality}'")).hint("low|medium|high|auto")
                );
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "set_web_quality",
                    "bundle_id": bundle_id,
                    "quality": quality,
                })],
                json!({}),
            ))
        }
        _ => Err(unknown_command("web", SPECS, name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_are_wireable() {
        for spec in SPECS {
            assert!(
                spec.validate().is_empty(),
                "{}: {:?}",
                spec.name,
                spec.validate()
            );
        }
    }

    #[test]
    fn tier_abi_embed_inspect() {
        let tier = handle(
            "web_pack_tier_inspect",
            &json!({"wasm": true, "webgl2": true}),
        )
        .unwrap();
        assert_eq!(tier["report"]["webgpu_proof"], false);
        let no_wasm = handle("web_pack_tier_inspect", &json!({"webgl2": true})).unwrap();
        assert_eq!(no_wasm["report"]["tier"], "Unsupported");
        let abi = handle(
            "web_pack_abi_inspect",
            &json!({"host_versions": [1, 2], "core_versions": [2, 3]}),
        )
        .unwrap();
        assert_eq!(abi["report"]["ok"], true);
        let embed = handle(
            "web_pack_embed_inspect",
            &json!({"url": "https://example.com/bundle/?token=secret"}),
        )
        .unwrap();
        assert!(!embed["report"]["redacted_url"]
            .as_str()
            .unwrap()
            .contains("secret"));
    }

    #[test]
    fn quality_apply_validates() {
        assert!(handle(
            "web_pack_quality_apply",
            &json!({"bundle_id": "bundle-1", "quality": "ultra"})
        )
        .is_err());
        let out = handle(
            "web_pack_quality_apply",
            &json!({"bundle_id": "bundle-1", "quality": "auto", "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["op"], "set_web_quality");
    }
}
