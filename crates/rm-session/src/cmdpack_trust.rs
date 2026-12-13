//! Phase C: session/MCP/CLI surface for the trust pack
//! (`rm-core::trust_*`, domain H). License classification and
//! obligations are inspect-only; recording a license decision
//! for redistribution is the apply pair and demands explicit
//! confirmation when the class is strong-copyleft or unknown —
//! unknown is never assumed safe (trust_license law).

use serde_json::{json, Value};

use crate::cmdpack_common::{
    apply_envelope, arg, inspect_envelope, invalid, opt_bool, req_str, spec_for, str_array,
    unknown_command, ArgKind, PackSpec,
};
use crate::registry::{ApprovalClass, CapabilityClass, JournalExclusion};
use crate::SessionResult;
use rm_core::trust_license::{
    classify, is_core_feature, obligations, parse_license_expr, LicenseClass, CORE_FEATURES,
};

const READ: CapabilityClass = CapabilityClass::Read;
const RO: Option<JournalExclusion> = Some(JournalExclusion::ReadOnly);

pub const SPECS: &[PackSpec] = &[
    PackSpec {
        name: "trust_license_inspect", pack: "trust", category: "trust",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "Classify SPDX license ids and parse a license expression into obligations; unrecognised ids classify unknown, never safe",
        cli: &["trust-license", "inspect"],
        args: &[
            arg("spdx_ids", ArgKind::Arr, false, "SPDX identifiers to classify"),
            arg("expression", ArgKind::Str, false, "SPDX expression, e.g. MIT OR Apache-2.0"),
        ],
    },
    PackSpec {
        name: "trust_features_inspect", pack: "trust", category: "trust",
        mutating: false, journaled: false, capability: READ,
        approval: ApprovalClass::None, confirm_arg: None, journal_exclusion: RO,
        description: "List core (never paywalled) features and check whether named features are core",
        cli: &["trust-features", "inspect"],
        args: &[arg("features", ArgKind::Arr, false, "Feature names to check")],
    },
    PackSpec {
        name: "trust_license_decision_apply", pack: "trust", category: "trust",
        mutating: true, journaled: true, capability: CapabilityClass::Write,
        approval: ApprovalClass::Destructive, confirm_arg: Some("confirm_decision"),
        journal_exclusion: None,
        description: "Record a redistribution license decision for an asset (effect plan: record_license_decision); strong-copyleft/unknown classes require confirm_decision",
        cli: &["trust-license-decision", "apply"],
        args: &[
            arg("asset", ArgKind::Str, true, "Asset identifier the decision covers"),
            arg("spdx_id", ArgKind::Str, true, "SPDX identifier decided on"),
            arg("confirm_decision", ArgKind::Bool, false, "Confirm, required for strong-copyleft/unknown"),
        ],
    },
];

fn class_name(class: LicenseClass) -> &'static str {
    match class {
        LicenseClass::Permissive => "permissive",
        LicenseClass::WeakCopyleft => "weak_copyleft",
        LicenseClass::StrongCopyleft => "strong_copyleft",
        LicenseClass::Proprietary => "proprietary",
        LicenseClass::Unknown => "unknown",
    }
}

pub fn handle(name: &str, args: &Value) -> SessionResult<Value> {
    let spec = spec_for(SPECS, name).ok_or_else(|| unknown_command("trust", SPECS, name))?;
    match name {
        "trust_license_inspect" => {
            spec.check_args(args)?;
            let ids = str_array(args, "spdx_ids")?;
            let expression = args.get("expression").and_then(Value::as_str);
            if ids.is_empty() && expression.is_none() {
                return Err(invalid("provide spdx_ids and/or expression"));
            }
            let parsed = match expression {
                Some(text) => {
                    let expr = parse_license_expr(text)
                        .map_err(|e| invalid(format!("license expression: {e}")))?;
                    Some(json!({
                        "expression": text,
                        "obligations": obligations(&expr).iter()
                            .map(|o| format!("{o:?}")).collect::<Vec<_>>(),
                    }))
                }
                None => None,
            };
            Ok(inspect_envelope(
                spec,
                json!({
                    "licenses": ids.iter().map(|id| json!({
                        "spdx_id": id,
                        "class": class_name(classify(id)),
                    })).collect::<Vec<_>>(),
                    "parsed": parsed,
                }),
            ))
        }
        "trust_features_inspect" => {
            spec.check_args(args)?;
            let features = str_array(args, "features")?;
            Ok(inspect_envelope(
                spec,
                json!({
                    "core_features": CORE_FEATURES,
                    "checked": features.iter().map(|f| json!({
                        "feature": f, "core": is_core_feature(f),
                    })).collect::<Vec<_>>(),
                }),
            ))
        }
        "trust_license_decision_apply" => {
            // Confirm gate is conditional on class, so check the
            // schema here and the confirm arg below (the spec
            // still declares it for registry/MCP honesty).
            spec.check_args(args)?;
            let dry_run = opt_bool(args, "dry_run", false);
            let asset = req_str(args, "asset")?;
            let spdx_id = req_str(args, "spdx_id")?;
            let class = classify(spdx_id);
            let risky = matches!(
                class,
                LicenseClass::StrongCopyleft | LicenseClass::Unknown | LicenseClass::Proprietary
            );
            if risky && !opt_bool(args, "confirm_decision", false) {
                return Err(crate::StructuredError::new(
                    "confirmation_required",
                    format!(
                        "{spdx_id} classifies {}; recording a redistribution decision needs confirm_decision=true",
                        class_name(class)
                    ),
                )
                .hint("inspect obligations first via trust_license_inspect"));
            }
            Ok(apply_envelope(
                spec,
                dry_run,
                vec![json!({
                    "op": "record_license_decision",
                    "asset": asset,
                    "spdx_id": spdx_id,
                    "class": class_name(class),
                })],
                json!({"risky_class": risky}),
            ))
        }
        _ => Err(unknown_command("trust", SPECS, name)),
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
    fn license_inspect_classifies_and_parses() {
        let out = handle(
            "trust_license_inspect",
            &json!({"spdx_ids": ["MIT", "Made-Up-1.0"], "expression": "MIT OR Apache-2.0"}),
        )
        .unwrap();
        assert_eq!(out["report"]["licenses"][0]["class"], "permissive");
        assert_eq!(out["report"]["licenses"][1]["class"], "unknown");
        assert!(out["report"]["parsed"]["obligations"].is_array());
    }

    #[test]
    fn decision_gate_by_class() {
        let ok = handle(
            "trust_license_decision_apply",
            &json!({"asset": "hero.glb", "spdx_id": "MIT", "dry_run": true}),
        )
        .unwrap();
        assert_eq!(ok["effects"][0]["class"], "permissive");
        assert!(handle(
            "trust_license_decision_apply",
            &json!({"asset": "hero.glb", "spdx_id": "Made-Up-1.0"})
        )
        .is_err());
    }
}
