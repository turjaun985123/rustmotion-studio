//! Phase C: session/MCP/CLI surface for the production pack
//! (`rm-encoding::pack_*`, `rm-audio::pack_audio_qa`,
//! `rm-compositor::pack_*`; domain G production remainder).
//! Delivery planning is inspect; scheduling a delivery batch
//! is the apply pair (final-delivery approval, artifact
//! journal exclusion — recovery must not regenerate outputs).

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_str, opt_u64, req_str, spec_for, str_array,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;
use rm_audio::pack_audio_qa::{loudness_target, loudness_targets};
use rm_encoding::pack_compliance::metadata_redaction_fields;
use rm_encoding::pack_delivery::{missing_bundle_roles, social_renditions};
use rm_encoding::pack_schedule_cost::{chunk_plan, failure_retryable, suggested_chunk_frames};

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "production_delivery_inspect", pack: "production", category: "production",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Social/platform rendition ladder at an fps plus loudness targets (planning constants, re-verify per platform)",
        cli: &["production-delivery", "inspect"],
        args: &[
            arg("fps", ArgKind::UInt, false, "Frames per second (default 30)"),
            arg("platform", ArgKind::Str, false, "Loudness target platform filter"),
        ],
    },
    PackSpec {
        name: "production_bundle_inspect", pack: "production", category: "production",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Archival bundle completeness: which required roles are missing from the supplied set, plus metadata fields that must be redacted before publishing",
        cli: &["production-bundle", "inspect"],
        args: &[arg("present_roles", ArgKind::Arr, true, "Bundle roles already present")],
    },
    PackSpec {
        name: "production_schedule_inspect", pack: "production", category: "production",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Encode chunk plan for a frame count and worker count, and whether a failure code is retryable",
        cli: &["production-schedule", "inspect"],
        args: &[
            arg("total_frames", ArgKind::UInt, true, "Total frames to encode"),
            arg("workers", ArgKind::UInt, false, "Worker count for chunk sizing (default 1)"),
            arg("chunk_frames", ArgKind::UInt, false, "Explicit chunk size override"),
            arg("failure_code", ArgKind::Str, false, "Failure code to classify for retry"),
        ],
    },
    PackSpec {
        name: "production_delivery_apply", pack: "production", category: "production",
        mutating: true, journaled: false, capability: CapabilityClass::Export,
        approval: ApprovalClass::FinalDelivery, confirm_arg: Some("confirm_delivery"),
        journal_exclusion: Some(JournalExclusion::Artifact),
        description: "Schedule a delivery batch (effect plan: schedule_delivery with rendition + chunk plan); confirm_delivery required",
        cli: &["production-delivery", "apply"],
        args: &[
            arg("platform", ArgKind::Str, true, "Delivery platform"),
            arg("total_frames", ArgKind::UInt, true, "Total frames"),
            arg("fps", ArgKind::UInt, false, "Frames per second (default 30)"),
            arg("workers", ArgKind::UInt, false, "Worker count (default 1)"),
            arg("confirm_delivery", ArgKind::Bool, false, "Confirm final delivery scheduling"),
        ],
    },
];

fn fps_arg(args: &Value) -> SessionResult<u32> {
    let fps = opt_u64(args, "fps").unwrap_or(30);
    if fps == 0 || fps > 240 {
        return Err(invalid("fps must be in 1..=240"));
    }
    Ok(fps as u32)
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("production", SPECS, name))?;
    match name {
        "production_delivery_inspect" => {
            spec.check_args(args)?;
            let fps = fps_arg(args)?;
            let renditions = social_renditions(fps);
            let targets = match opt_str(args, "platform") {
                Some(platform) => loudness_target(platform).into_iter().collect::<Vec<_>>(),
                None => loudness_targets(),
            };
            Ok(inspect_envelope(
                spec,
                json!({
                    "fps": fps,
                    "renditions": renditions.iter().map(|r| json!({
                        "platform": r.platform,
                        "crop_aspect": [r.crop_aspect.0, r.crop_aspect.1],
                        "max_duration_secs": r.max_duration_secs,
                    })).collect::<Vec<_>>(),
                    "loudness_targets": targets.iter().map(|t| json!({
                        "platform": t.platform,
                        "integrated_lufs": t.integrated_lufs,
                        "tolerance_lu": t.tolerance_lu,
                        "true_peak_dbtp": t.true_peak_dbtp,
                    })).collect::<Vec<_>>(),
                }),
            ))
        }
        "production_bundle_inspect" => {
            spec.check_args(args)?;
            let present = str_array(args, "present_roles")?;
            let present_refs: Vec<&str> = present.iter().map(String::as_str).collect();
            let missing = missing_bundle_roles(&present_refs);
            Ok(inspect_envelope(
                spec,
                json!({
                    "complete": missing.is_empty(),
                    "missing_roles": missing,
                    "metadata_redaction_fields": metadata_redaction_fields(),
                }),
            ))
        }
        "production_schedule_inspect" => {
            spec.check_args(args)?;
            let total = opt_u64(args, "total_frames")
                .ok_or_else(|| invalid("missing argument 'total_frames'"))?;
            let workers = opt_u64(args, "workers").unwrap_or(1);
            if workers == 0 || workers > 1024 {
                return Err(invalid("workers must be in 1..=1024"));
            }
            let chunk = match opt_u64(args, "chunk_frames") {
                Some(c) if c > 0 => c,
                Some(_) => return Err(invalid("chunk_frames must be > 0")),
                None => suggested_chunk_frames(total, workers as u32),
            };
            let chunks = chunk_plan(total, chunk);
            Ok(inspect_envelope(
                spec,
                json!({
                    "total_frames": total,
                    "chunk_frames": chunk,
                    "chunks": chunks.iter().map(|c| json!({
                        "index": c.index, "start_frame": c.start_frame,
                        "frame_count": c.frame_count,
                    })).collect::<Vec<_>>(),
                    "failure_retryable": opt_str(args, "failure_code").map(failure_retryable),
                }),
            ))
        }
        "production_delivery_apply" => {
            let dry_run = spec.check_apply(args)?;
            let platform = req_str(args, "platform")?;
            let total = opt_u64(args, "total_frames")
                .ok_or_else(|| invalid("missing argument 'total_frames'"))?;
            if total == 0 {
                return Err(invalid("total_frames must be > 0 for delivery"));
            }
            let fps = fps_arg(args)?;
            let workers = opt_u64(args, "workers").unwrap_or(1).clamp(1, 1024);
            let known = social_renditions(fps)
                .iter()
                .any(|r| r.platform == platform)
                || loudness_target(platform).is_some();
            if !known {
                return Err(invalid(format!("unknown delivery platform '{platform}'"))
                    .hint("see production_delivery_inspect"));
            }
            let chunk = suggested_chunk_frames(total, workers as u32);
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "schedule_delivery",
                    "platform": platform,
                    "total_frames": total,
                    "fps": fps,
                    "chunk_frames": chunk,
                    "chunk_count": chunk_plan(total, chunk).len(),
                })],
                json!({}),
            ))
        }
        _ => Err(unknown_command("production", SPECS, name)),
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
    fn delivery_and_schedule_inspect() {
        let out = handle("production_delivery_inspect", &json!({"fps": 30})).unwrap();
        assert!(!out["report"]["renditions"].as_array().unwrap().is_empty());
        let sched = handle(
            "production_schedule_inspect",
            &json!({"total_frames": 300, "workers": 2}),
        )
        .unwrap();
        let covered: u64 = sched["report"]["chunks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["frame_count"].as_u64().unwrap())
            .sum();
        assert_eq!(covered, 300);
    }

    #[test]
    fn delivery_apply_needs_confirm_and_known_platform() {
        let insp = handle("production_delivery_inspect", &json!({})).unwrap();
        let platform = insp["report"]["renditions"][0]["platform"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(handle(
            "production_delivery_apply",
            &json!({"platform": platform, "total_frames": 90})
        )
        .is_err());
        let out = handle(
            "production_delivery_apply",
            &json!({"platform": platform, "total_frames": 90,
                    "confirm_delivery": true, "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["op"], "schedule_delivery");
    }
}
