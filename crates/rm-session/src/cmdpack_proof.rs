//! Phase C: session/MCP/CLI surface for the proof pack
//! (`rm-core::proof_*` / `verify_*`). Claims are judged against
//! required evidence kinds; recording a claim is the apply pair
//! and refuses when required evidence is missing — a claim
//! without its evidence is exactly what the proof pack exists
//! to prevent. No cell is closed by these handlers.

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_u64, req_str, spec_for, str_array,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;
use rm_core::proof_golden::{hamming_distance, parse_block_hash};
use rm_core::proof_manifest::{
    is_sha256_hex, judge_evidence_age, required_evidence, ClaimKind, EvidenceKind,
};

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "proof_claim_inspect", pack: "proof", category: "proof",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Required evidence kinds for a claim kind (render_output|wave_close|release|performance|compatibility|acceptance_demo) and which supplied evidence is missing",
        cli: &["proof-claim", "inspect"],
        args: &[
            arg("claim_kind", ArgKind::Str, true, "Claim kind"),
            arg("evidence", ArgKind::Arr, false, "Evidence kinds already held"),
        ],
    },
    PackSpec {
        name: "proof_evidence_inspect", pack: "proof", category: "proof",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Judge evidence freshness (ages vs max age) and sha256 shape of supplied digests",
        cli: &["proof-evidence", "inspect"],
        args: &[
            arg("max_age_days", ArgKind::UInt, false, "Freshness limit in days (default 30)"),
            arg("ages_days", ArgKind::Arr, false, "Evidence ages in days"),
            arg("sha256", ArgKind::Arr, false, "Digests to shape-check"),
        ],
    },
    PackSpec {
        name: "proof_golden_inspect", pack: "proof", category: "proof",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Hamming distance between two golden block hashes (perceptual drift measure, not a pass/fail verdict)",
        cli: &["proof-golden", "inspect"],
        args: &[
            arg("golden_hash", ArgKind::Str, true, "Golden block hash text"),
            arg("got_hash", ArgKind::Str, true, "Candidate block hash text"),
        ],
    },
    PackSpec {
        name: "proof_claim_apply", pack: "proof", category: "proof",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: None,
        description: "Record a proof claim with its evidence kinds (effect plan: record_proof_claim); refused while required evidence is missing",
        cli: &["proof-claim", "apply"],
        args: &[
            arg("claim_kind", ArgKind::Str, true, "Claim kind"),
            arg("claim", ArgKind::Str, true, "Claim text"),
            arg("evidence", ArgKind::Arr, true, "Evidence kinds backing the claim"),
        ],
    },
];

fn parse_claim(text: &str) -> SessionResult<ClaimKind> {
    match text {
        "render_output" => Ok(ClaimKind::RenderOutput),
        "wave_close" => Ok(ClaimKind::WaveClose),
        "release" => Ok(ClaimKind::Release),
        "performance" => Ok(ClaimKind::Performance),
        "compatibility" => Ok(ClaimKind::Compatibility),
        "acceptance_demo" => Ok(ClaimKind::AcceptanceDemo),
        other => Err(invalid(format!("unknown claim_kind '{other}'"))
            .hint("render_output|wave_close|release|performance|compatibility|acceptance_demo")),
    }
}

fn evidence_name(kind: EvidenceKind) -> String {
    // Debug name in snake_case: CiRun -> ci_run.
    let debug = format!("{kind:?}");
    let mut out = String::new();
    for (i, c) in debug.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

fn missing_evidence(claim: ClaimKind, held: &[String]) -> Vec<String> {
    required_evidence(claim)
        .iter()
        .map(|k| evidence_name(*k))
        .filter(|name| !held.iter().any(|h| h == name))
        .collect()
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("proof", SPECS, name))?;
    match name {
        "proof_claim_inspect" => {
            spec.check_args(args)?;
            let claim = parse_claim(req_str(args, "claim_kind")?)?;
            let held = str_array(args, "evidence")?;
            let required: Vec<String> = required_evidence(claim)
                .iter()
                .map(|k| evidence_name(*k))
                .collect();
            let missing = missing_evidence(claim, &held);
            Ok(inspect_envelope(
                spec,
                json!({
                    "required_evidence": required,
                    "held": held,
                    "missing": missing,
                    "satisfied": missing.is_empty(),
                }),
            ))
        }
        "proof_evidence_inspect" => {
            spec.check_args(args)?;
            let max_age = u32::try_from(opt_u64(args, "max_age_days").unwrap_or(30))
                .map_err(|_| invalid("max_age_days too large"))?;
            let ages: Vec<u32> = args
                .get("ages_days")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|v| {
                            v.as_u64()
                                .and_then(|n| u32::try_from(n).ok())
                                .ok_or_else(|| invalid("ages_days must be unsigned integers"))
                        })
                        .collect::<SessionResult<Vec<u32>>>()
                })
                .transpose()?
                .unwrap_or_default();
            let digests = str_array(args, "sha256")?;
            Ok(inspect_envelope(
                spec,
                json!({
                    "age_problems": judge_evidence_age(max_age, &ages),
                    "digests": digests.iter().map(|d| json!({
                        "sha256": d, "well_formed": is_sha256_hex(d),
                    })).collect::<Vec<_>>(),
                }),
            ))
        }
        "proof_golden_inspect" => {
            spec.check_args(args)?;
            let golden = parse_block_hash(req_str(args, "golden_hash")?)
                .ok_or_else(|| invalid("golden_hash is not a block hash"))?;
            let got = parse_block_hash(req_str(args, "got_hash")?)
                .ok_or_else(|| invalid("got_hash is not a block hash"))?;
            Ok(inspect_envelope(
                spec,
                json!({"hamming_distance": hamming_distance(golden, got)}),
            ))
        }
        "proof_claim_apply" => {
            let dry_run = spec.check_apply(args)?;
            let claim_kind_text = req_str(args, "claim_kind")?;
            let claim = parse_claim(claim_kind_text)?;
            let claim_text = req_str(args, "claim")?;
            let held = str_array(args, "evidence")?;
            let missing = missing_evidence(claim, &held);
            if !missing.is_empty() {
                return Err(invalid(format!(
                    "claim lacks required evidence: {}",
                    missing.join(", ")
                ))
                .hint("gather the missing evidence kinds, then record the claim"));
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "record_proof_claim",
                    "claim_kind": claim_kind_text,
                    "claim": claim_text,
                    "evidence": held,
                })],
                json!({"satisfied": true}),
            ))
        }
        _ => Err(unknown_command("proof", SPECS, name)),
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
    fn claim_inspect_then_apply_gate() {
        let insp = handle("proof_claim_inspect", &json!({"claim_kind": "wave_close"})).unwrap();
        let required = insp["report"]["required_evidence"].clone();
        assert_eq!(insp["report"]["satisfied"], false);
        // Recording without evidence refuses; with the required
        // set (read back from inspect) it plans cleanly.
        assert!(handle(
            "proof_claim_apply",
            &json!({"claim_kind": "wave_close", "claim": "done", "evidence": []})
        )
        .is_err());
        let out = handle(
            "proof_claim_apply",
            &json!({"claim_kind": "wave_close", "claim": "done",
                    "evidence": required, "dry_run": true}),
        )
        .unwrap();
        assert_eq!(out["effects"][0]["op"], "record_proof_claim");
    }

    #[test]
    fn evidence_and_golden_inspect() {
        let out = handle(
            "proof_evidence_inspect",
            &json!({"ages_days": [1, 90], "max_age_days": 30,
                    "sha256": ["abc", "a".repeat(64)]}),
        )
        .unwrap();
        assert_eq!(out["report"]["digests"][0]["well_formed"], false);
        assert_eq!(out["report"]["digests"][1]["well_formed"], true);
        assert!(handle(
            "proof_golden_inspect",
            &json!({"golden_hash": "zz", "got_hash": "zz"})
        )
        .is_err());
    }
}
