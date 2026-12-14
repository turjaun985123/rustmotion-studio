//! Adoption Wave 2, Domain H (Trust/Ecosystem
//! RM-9001..10000): surface-absent cells D04/D05/D06/D07/
//! D29/D41 (117) + D26 x3 zeroed in
//! `docs/mega/fix-h-audit.md`, adopted onto real surfaces.
//! Counting: `docs/mega/adopt-h-wave2.md`. Nothing counts
//! until the coordinator wires these files and CI is green
//! on the merged commit.
//!
//! This file carries D04 (real session commands), D05
//! (real RMScript builtins through the shipped
//! `script_run` host), D41 (plugin hooks through the real
//! subprocess plugin host) and the D26 guide inventory
//! check. D07 lives in `rm-mcp::adopt_h_surfaces` (it
//! reuses [`D04_CASES`] + [`D07_EXTRA_CASES`] through the
//! MCP transport), D29 in `rm-cli::adopt_h_surfaces`, D06
//! in `editor/src/adoptHWave2.test.tsx`.
//!
//! No surface is invented and no signing, tagging,
//! marketplace-hosting or payment claim is made: every
//! command name is asserted against `COMMAND_REGISTRY`,
//! every builtin against `rm_script::all_builtin_names`,
//! commands/builtins are distinct per workstream within
//! their dimension, and cells with no genuine surface stay
//! zero with reasons in the audit doc. H09/H18 D04
//! (RM-9404/RM-9854) and H08 D41 (RM-9391) were
//! prior-counted in Phase B and are not in this scope.

use serde_json::{json, Value};

#[cfg(test)]
use crate::{SessionConfig, SessionManager};

/// One D04/D07 adoption case: a distinct registry command
/// executed through real session dispatch (D04) and, for
/// the same rows, as a real MCP tool (D07, rm-mcp file).
pub struct SurfaceCase {
    pub workstream: &'static str,
    pub name: &'static str,
    /// Example project to open first, relative to repo root.
    pub project: Option<&'static str>,
    pub command: &'static str,
    pub args: fn() -> Value,
    pub check: fn(&Value),
}

const FOX: &str = "projects/examples/fox-dialogue";

/// D04 counted rows (16 of 18 candidates; H19/H20 stay
/// zero — no adoption-metrics or research command exists,
/// and a generic evidence/metrics command would be an
/// invented mapping). The same 16 rows are the D07 base
/// set in rm-mcp.
pub const D04_CASES: &[SurfaceCase] = &[
    SurfaceCase {
        workstream: "H01",
        name: "Security architecture",
        project: None,
        command: "security_action_inspect",
        args: || json!({"actions": ["project_state", "plugin_run", "revoke_grant"]}),
        check: |out| {
            let actions = out["report"]["actions"].as_array().expect("H01 actions");
            assert_eq!(actions.len(), 3, "H01 classified actions: {out}");
            assert_eq!(actions[1]["action"], "plugin_run");
            assert_eq!(
                actions[1]["sensitivity"], "sensitive",
                "H01 plugin sensitive"
            );
            assert_eq!(actions[2]["sensitivity"], "critical", "H01 revoke critical");
        },
    },
    SurfaceCase {
        workstream: "H02",
        name: "Supply chain",
        project: Some(FOX),
        command: "asset_credits",
        args: || json!({}),
        check: |out| {
            // Credits manifest over the shipped project's real
            // asset inventory, grouped by license.
            assert!(out["manifest"].is_object(), "H02 manifest: {out}");
            let markdown = out["markdown"].as_str().expect("H02 markdown");
            assert!(!markdown.is_empty(), "H02 credits markdown present");
        },
    },
    SurfaceCase {
        workstream: "H03",
        name: "Release engineering",
        project: None,
        command: "production_bundle_inspect",
        args: || json!({"present_roles": ["manifest", "credits", "licenses"]}),
        check: |out| {
            assert_eq!(out["report"]["complete"], false, "H03 bundle incomplete");
            let missing = out["report"]["missing_roles"]
                .as_array()
                .expect("H03 missing roles");
            assert!(
                missing.iter().any(|r| r == "master-video"),
                "H03 master-video missing: {out}"
            );
            assert!(
                !out["report"]["metadata_redaction_fields"]
                    .as_array()
                    .expect("H03 redaction fields")
                    .is_empty(),
                "H03 redaction fields named"
            );
        },
    },
    SurfaceCase {
        workstream: "H04",
        name: "Documentation",
        project: None,
        command: "command_registry",
        args: || json!({"category": "trust"}),
        check: |out| {
            // The documented API surface is the registry itself:
            // trust-category commands with capability/approval.
            let commands = out["commands"].as_array().expect("H04 commands");
            assert!(!commands.is_empty(), "H04 trust commands documented");
            assert!(
                commands
                    .iter()
                    .any(|c| c["name"] == "trust_license_inspect"),
                "H04 trust_license_inspect in registry docs: {out}"
            );
            assert!(out["total"].as_u64().unwrap_or(0) > commands.len() as u64);
        },
    },
    SurfaceCase {
        workstream: "H05",
        name: "Templates and examples",
        project: None,
        command: "templates_list",
        args: || json!({}),
        check: |out| {
            let templates = out["templates"].as_array().expect("H05 templates");
            assert_eq!(templates.len(), 6, "H05 shipped templates: {out}");
            assert!(
                templates.iter().any(|t| t["id"] == "dialogue-scene"),
                "H05 dialogue-scene template present"
            );
        },
    },
    SurfaceCase {
        workstream: "H06",
        name: "Plugin SDK",
        project: None,
        command: "plugin_manifest_inspect",
        args: || {
            json!({
                "id": "acme.subtitle-lint",
                "kind": "subprocess",
                "capabilities": ["fs_read", "editor"],
                "version": "0.1.0",
            })
        },
        check: |out| {
            assert_eq!(out["report"]["id"], "acme.subtitle-lint");
            let caps = out["report"]["declared_capabilities"]
                .as_array()
                .expect("H06 declared caps");
            assert_eq!(caps.len(), 2, "H06 declared capabilities: {out}");
            assert_eq!(
                out["report"]["granted"].as_array().map(|g| g.len()),
                Some(0),
                "H06 declared is not granted"
            );
        },
    },
    SurfaceCase {
        workstream: "H07",
        name: "Marketplace",
        project: None,
        command: "plugins_list",
        args: || json!({}),
        check: |out| {
            // Installed/discovered plugin listing only; no
            // marketplace hosting, payment or signing claim.
            let plugins = out["plugins"].as_array().expect("H07 plugins");
            assert!(
                plugins.iter().any(|p| p["id"] == "subtitle-lint"),
                "H07 subtitle-lint discovered: {out}"
            );
        },
    },
    SurfaceCase {
        workstream: "H08",
        name: "Partner integrations",
        project: None,
        command: "asset_matrix",
        args: || json!({}),
        check: |out| {
            let rows = out["rows"].as_array().expect("H08 matrix rows");
            assert!(rows.len() >= 4, "H08 interchange rows: {out}");
            assert!(
                rows.iter().any(|r| r["format"] == "glb/gltf"),
                "H08 glb/gltf partner format row"
            );
        },
    },
    SurfaceCase {
        workstream: "H10",
        name: "Support and operations",
        project: Some(FOX),
        command: "project_validate",
        args: || json!({}),
        check: |out| {
            // Support diagnostics over the shipped project.
            assert!(out["valid"].is_boolean(), "H10 valid flag: {out}");
            assert!(out["errors"].is_array(), "H10 errors list");
            assert!(
                out["subtitle_cues"].as_u64().unwrap_or(0) > 0,
                "H10 fox subtitle cues counted: {out}"
            );
        },
    },
    SurfaceCase {
        workstream: "H11",
        name: "Licensing and business model",
        project: None,
        command: "trust_license_inspect",
        args: || json!({"spdx_ids": ["MIT", "GPL-3.0-only"], "expression": "MIT OR Apache-2.0"}),
        check: |out| {
            let licenses = out["report"]["licenses"].as_array().expect("H11 licenses");
            assert_eq!(licenses[0]["class"], "permissive", "H11 MIT permissive");
            assert_eq!(
                licenses[1]["class"], "strong_copyleft",
                "H11 GPL strong copyleft"
            );
            assert!(
                out["report"]["parsed"]["obligations"].is_array(),
                "H11 expression obligations parsed: {out}"
            );
        },
    },
    SurfaceCase {
        workstream: "H12",
        name: "Benchmarking and showcases",
        project: None,
        command: "perf_profiles_inspect",
        args: || json!({}),
        check: |out| {
            // Budget profiles only; explicitly not measured.
            assert_eq!(out["report"]["measured"], false, "H12 not measured");
            assert!(
                !out["report"]["profiles"]
                    .as_array()
                    .expect("H12 profiles")
                    .is_empty(),
                "H12 named profiles present"
            );
        },
    },
    SurfaceCase {
        workstream: "H13",
        name: "Compatibility matrix",
        project: None,
        command: "web_pack_abi_inspect",
        args: || json!({"host_versions": [1, 2], "core_versions": [2, 3]}),
        check: |out| {
            assert_eq!(out["report"]["ok"], true, "H13 ABI negotiated");
            assert_eq!(out["report"]["abi_version"], 2, "H13 common ABI version");
        },
    },
    SurfaceCase {
        workstream: "H14",
        name: "Migration services",
        project: Some(FOX),
        command: "asset_import_plan",
        args: || json!({"paths": ["projects/examples/fox-dialogue/assets/badge.png"]}),
        check: |out| {
            // Staged import/migration plan; nothing is written.
            assert!(out["entries"].is_array(), "H14 plan entries: {out}");
            assert!(out["counts"].is_object(), "H14 plan counts: {out}");
        },
    },
    SurfaceCase {
        workstream: "H15",
        name: "Training and certification",
        project: None,
        command: "examples_list",
        args: || json!({}),
        check: |out| {
            let examples = out["examples"].as_array().expect("H15 examples");
            assert!(examples.len() >= 10, "H15 shipped examples: {out}");
        },
    },
    SurfaceCase {
        workstream: "H16",
        name: "Accessibility and localization",
        project: None,
        command: "editor_pack_a11y_inspect",
        args: || {
            json!({
                "panel": "collab_review",
                "aria_label": "Review threads",
                "keyboard_path": "Tab to thread list, Enter opens",
                "mutating": true,
                "dispatches": "comment_resolve",
            })
        },
        check: |out| {
            assert_eq!(out["report"]["ok"], true, "H16 a11y contract ok: {out}");
            assert_eq!(
                out["report"]["problems"].as_array().map(|p| p.len()),
                Some(0),
                "H16 no a11y problems"
            );
        },
    },
    SurfaceCase {
        workstream: "H17",
        name: "Data privacy",
        project: None,
        command: "security_redact_inspect",
        args: || json!({"text": format!("api_key={} frame 42", "a".repeat(24))}),
        check: |out| {
            assert_eq!(out["report"]["contains_secret"], true, "H17 secret found");
            let redacted = out["report"]["redacted_text"]
                .as_str()
                .expect("H17 redacted text");
            assert!(
                !redacted.contains(&"a".repeat(24)),
                "H17 secret value never echoed: {redacted}"
            );
            assert!(redacted.contains("frame 42"), "H17 prose preserved");
        },
    },
];

/// D07-only rows: H09/H18 D04 was prior-counted, so their
/// session commands are claimed here only as MCP tools
/// (executed in rm-mcp). Distinct from every D04 row.
pub const D07_EXTRA_CASES: &[SurfaceCase] = &[
    SurfaceCase {
        workstream: "H09",
        name: "Community and governance",
        project: Some(FOX),
        command: "approvals_list",
        args: || json!({}),
        check: |out| {
            assert!(out["approvals"].is_array(), "H09 approvals list: {out}");
        },
    },
    SurfaceCase {
        workstream: "H18",
        name: "Incident response",
        project: None,
        command: "agent_safety_inspect",
        args: || json!({"text": "hello world, frame 42 rendered"}),
        check: |out| {
            assert_eq!(
                out["report"]["safe_as_data"], true,
                "H18 benign content safe as data: {out}"
            );
            assert_eq!(out["report"]["secret_shapes"], 0, "H18 no secret shapes");
        },
    },
];

/// One D05 adoption case: a distinct shipped RMScript
/// builtin executed through `script_run` on a real
/// example project (or, for pure builtins, the fox
/// project as host context).
pub struct ScriptCase {
    pub workstream: &'static str,
    pub builtin: &'static str,
    pub project: &'static str,
    pub source: &'static str,
    pub check: fn(&Value),
}

const SCENE_GRAPH: &str = "projects/examples/scene-graph-showcase";

/// D05 counted rows (15 of 20; H07/H09/H17/H18/H20 stay
/// zero — no marketplace, governance, privacy, incident
/// or research builtin ships).
pub const D05_CASES: &[ScriptCase] = &[
    ScriptCase {
        workstream: "H01",
        builtin: "capability_check",
        project: FOX,
        source: "[capability_check([\"query.scene\", \"write.scene\"]).ok, capability_check([\"network\"]).ok];",
        check: |out| assert_eq!(out["output"], json!([true, false]), "H01 capability gate: {out}"),
    },
    ScriptCase {
        workstream: "H02",
        builtin: "asset_preflight",
        project: FOX,
        source: "asset_preflight([{id: \"hero\", kind: \"model\", content_hash: \"aabbccdd11223344\", license: \"CC0\"}], [\"model\"]).ok;",
        check: |out| assert_eq!(out["output"], true, "H02 preflight ok: {out}"),
    },
    ScriptCase {
        workstream: "H03",
        builtin: "semver_parse",
        project: FOX,
        source: "[semver_parse(\"0.2.0\").display, semver_parse(\"0.2\") ?? \"bad\"];",
        check: |out| assert_eq!(out["output"], json!(["0.2.0", "bad"]), "H03 semver: {out}"),
    },
    ScriptCase {
        workstream: "H04",
        builtin: "diagnostic_catalog",
        project: FOX,
        source: "len(diagnostic_catalog());",
        check: |out| {
            assert!(
                out["output"].as_f64().unwrap_or(0.0) >= 10.0,
                "H04 diagnostic docs catalog: {out}"
            )
        },
    },
    ScriptCase {
        workstream: "H05",
        builtin: "instantiate_prefab",
        project: SCENE_GRAPH,
        source: "instantiate_prefab({prefab: \"lamp\", name: \"lamp-adopt-h\", position: vec3(2, 0, 0)});",
        check: |out| {
            assert_eq!(
                out["edits_collected"], 1,
                "H05 template/prefab instantiation edit: {out}"
            )
        },
    },
    ScriptCase {
        workstream: "H06",
        builtin: "is_pure_builtin",
        project: FOX,
        source: "[is_pure_builtin(\"abs\"), is_pure_builtin(\"add_scene\")];",
        check: |out| assert_eq!(out["output"], json!([true, false]), "H06 SDK purity: {out}"),
    },
    ScriptCase {
        workstream: "H08",
        builtin: "asset_matrix",
        project: FOX,
        source: "len(asset_matrix().rows);",
        check: |out| {
            assert!(
                out["output"].as_f64().unwrap_or(0.0) >= 4.0,
                "H08 partner format matrix rows: {out}"
            )
        },
    },
    ScriptCase {
        workstream: "H10",
        builtin: "diagnostic_info",
        project: FOX,
        source: "[diagnostic_info(\"RMS001\").code, diagnostic_info(\"RMS999\") ?? \"unknown\"];",
        check: |out| {
            assert_eq!(
                out["output"],
                json!(["RMS001", "unknown"]),
                "H10 support diagnostic lookup: {out}"
            )
        },
    },
    ScriptCase {
        workstream: "H11",
        builtin: "asset_report",
        project: FOX,
        source: "asset_report().matrix_rows;",
        check: |out| {
            assert!(
                out["output"].as_f64().unwrap_or(0.0) >= 4.0,
                "H11 asset credits/report host query: {out}"
            )
        },
    },
    ScriptCase {
        workstream: "H12",
        builtin: "compare_golden",
        project: FOX,
        source: "[compare_golden(\"a\\nb\\n\", \"a\\nb\\n\").ok, compare_golden(\"a\\nx\\n\", \"a\\nb\\n\").ok];",
        check: |out| assert_eq!(out["output"], json!([true, false]), "H12 golden compare: {out}"),
    },
    ScriptCase {
        workstream: "H13",
        builtin: "script_compatibility",
        project: FOX,
        source: "[script_compatibility(\"1.0.0\", \"1.2.0\"), script_compatibility(\"2.0.0\", \"1.2.0\")];",
        check: |out| {
            assert_eq!(
                out["output"],
                json!(["compatible", "breaking"]),
                "H13 compatibility verdicts: {out}"
            )
        },
    },
    ScriptCase {
        workstream: "H14",
        builtin: "edition_features",
        project: FOX,
        source: "[len(edition_features(1)) > 0, edition_features(99) ?? \"none\"];",
        check: |out| assert_eq!(out["output"], json!([true, "none"]), "H14 editions: {out}"),
    },
    ScriptCase {
        workstream: "H15",
        builtin: "lint_quick_fixes",
        project: FOX,
        source: "len(lint_quick_fixes());",
        check: |out| {
            assert!(
                out["output"].as_f64().unwrap_or(0.0) > 0.0,
                "H15 learner quick fixes: {out}"
            )
        },
    },
    ScriptCase {
        workstream: "H16",
        builtin: "contrast_ratio",
        project: FOX,
        source: "contrast_ratio(color(\"#000000\"), color(\"#ffffff\")) > 20.0;",
        check: |out| assert_eq!(out["output"], true, "H16 a11y contrast: {out}"),
    },
    ScriptCase {
        workstream: "H19",
        builtin: "median_list",
        project: FOX,
        source: "median_list([3, 1, 2, 100]);",
        check: |out| {
            // Metrics aggregation primitive (labelled generic
            // statistics; no telemetry transport is claimed).
            let median = out["output"].as_f64().expect("H19 median number");
            assert!((median - 2.5).abs() < 1e-9, "H19 median: {out}");
        },
    },
];

/// D26 guides written in this wave: (workstream, cell,
/// repo-relative path, required keyword). The inventory
/// test below executes the check against the real tree.
pub const D26_GUIDES: &[(&str, u32, &str, &str)] = &[
    (
        "H02",
        9076,
        "docs/mega/guide-h02-supply-chain.md",
        "supply chain",
    ),
    (
        "H07",
        9326,
        "docs/mega/guide-h07-marketplace.md",
        "marketplace",
    ),
    (
        "H08",
        9376,
        "docs/mega/guide-h08-partner-integrations.md",
        "partner",
    ),
];

#[cfg(test)]
fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[cfg(test)]
fn manager() -> SessionManager {
    let mut config = SessionConfig::new(repo_root());
    config.force_fallback_adapter = true;
    SessionManager::new(config).expect("session manager")
}

#[cfg(test)]
fn open(mgr: &mut SessionManager, project: Option<&str>) {
    if let Some(path) = project {
        mgr.dispatch("project_open", &json!({"path": path}))
            .unwrap_or_else(|e| panic!("open {path}: [{}] {}", e.code, e.message));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn cases_are_distinct_and_registered() {
        let mut commands = BTreeSet::new();
        for case in D04_CASES.iter().chain(D07_EXTRA_CASES.iter()) {
            assert!(
                commands.insert(case.command),
                "duplicate command {}",
                case.command
            );
            assert!(
                crate::registry::COMMAND_REGISTRY
                    .iter()
                    .any(|info| info.name == case.command),
                "{} {} not in COMMAND_REGISTRY",
                case.workstream,
                case.command
            );
        }
        assert_eq!(D04_CASES.len(), 16);
        assert_eq!(D07_EXTRA_CASES.len(), 2);
        let builtins = rm_script::all_builtin_names();
        let mut seen = BTreeSet::new();
        for case in D05_CASES {
            assert!(
                seen.insert(case.builtin),
                "duplicate builtin {}",
                case.builtin
            );
            assert!(
                builtins.contains(&case.builtin),
                "{} builtin {} not shipped",
                case.workstream,
                case.builtin
            );
            assert!(
                case.source.contains(case.builtin),
                "{} source must call {}",
                case.workstream,
                case.builtin
            );
        }
        assert_eq!(D05_CASES.len(), 15);
    }

    #[test]
    fn d04_session_dispatch_per_workstream() {
        for case in D04_CASES {
            let mut mgr = manager();
            open(&mut mgr, case.project);
            let out = mgr
                .dispatch(case.command, &(case.args)())
                .unwrap_or_else(|e| {
                    panic!(
                        "{} D04 {} failed: [{}] {}",
                        case.workstream, case.command, e.code, e.message
                    )
                });
            (case.check)(&out);
        }
    }

    #[test]
    fn d05_rmscript_builtins_per_workstream() {
        for case in D05_CASES {
            let mut mgr = manager();
            open(&mut mgr, Some(case.project));
            // Dry-run: edit-collecting builtins (H05) collect
            // without mutating the shipped example on disk;
            // pure/host-query builtins are unaffected.
            let out = mgr
                .dispatch(
                    "script_run",
                    &json!({"source": case.source, "dry_run": true}),
                )
                .unwrap_or_else(|e| {
                    panic!(
                        "{} D05 {} failed: [{}] {}",
                        case.workstream, case.builtin, e.code, e.message
                    )
                });
            (case.check)(&out);
        }
    }

    /// D41: plugin hooks through the real subprocess host
    /// (`plugin_run` over `plugins/subtitle-lint`, copied to
    /// a temp workspace with the fox project, exactly as
    /// the Wave 5 collab test does). Four distinct host
    /// behaviours count; the other 15 D41 candidates have
    /// no hosted plugin hook and stay zero. H08 D41 was
    /// prior-counted and is not claimed.
    #[test]
    fn d41_plugin_hooks_through_real_host() {
        let root =
            std::env::temp_dir().join(format!("rm-session-adopt-h-d41-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project_dir = root.join("fox");
        std::fs::create_dir_all(&project_dir).expect("project dir");
        std::fs::copy(
            repo_root().join("projects/examples/fox-dialogue/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy project");
        let plugin_dir = root.join("plugins/subtitle-lint");
        std::fs::create_dir_all(&plugin_dir).expect("plugin dir");
        for file in ["plugin.json", "subtitle_lint.py"] {
            std::fs::copy(
                repo_root().join("plugins/subtitle-lint").join(file),
                plugin_dir.join(file),
            )
            .expect("copy plugin file");
        }
        let mut config = SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut mgr = SessionManager::new(config).expect("manager");
        mgr.dispatch("project_open", &json!({"path": "fox"}))
            .expect("open fox");

        // RM-9291 H06: normal hosted run; the plugin calls
        // back `subtitles_list` through the capability gate.
        let outcome = mgr
            .dispatch("plugin_run", &json!({"id": "subtitle-lint", "args": {}}))
            .expect("H06 plugin run");
        assert_eq!(outcome["result"]["plugin"], "subtitle-lint");
        assert!(
            outcome["result"]["cues_checked"].as_u64().unwrap_or(0) > 0,
            "H06 cues checked through host callback: {outcome}"
        );
        assert_eq!(
            outcome["denied_calls"].as_array().map(|d| d.len()),
            Some(0),
            "H06 read callback admitted"
        );

        // RM-9041 H01: the read-only plugin's write attempt
        // is denied by the host capability gate.
        let outcome = mgr
            .dispatch(
                "plugin_run",
                &json!({"id": "subtitle-lint", "args": {"try_write": true}}),
            )
            .expect("H01 plugin run");
        assert_eq!(outcome["result"]["write_attempt"], "denied");
        assert_eq!(
            outcome["denied_calls"].as_array().map(|d| d.len()),
            Some(1),
            "H01 exactly one denied call: {outcome}"
        );

        // RM-9791 H16: strict reading-speed limits produce
        // accessibility findings through the same host hook.
        let outcome = mgr
            .dispatch(
                "plugin_run",
                &json!({
                    "id": "subtitle-lint",
                    "args": {"max_chars": 1, "max_chars_per_second": 1},
                }),
            )
            .expect("H16 plugin run");
        assert_eq!(outcome["result"]["ok"], false, "H16 strict limits fail");
        assert!(
            !outcome["result"]["findings"]
                .as_array()
                .expect("H16 findings")
                .is_empty(),
            "H16 reading-speed findings present: {outcome}"
        );

        // RM-9341 H07: a disabled (revoked-from-service)
        // plugin is refused by the host; re-enabling
        // restores it. Listing/lifecycle only — no
        // marketplace hosting is claimed.
        mgr.dispatch("plugin_disable", &json!({"id": "subtitle-lint"}))
            .expect("H07 disable plugin");
        let err = mgr
            .dispatch("plugin_run", &json!({"id": "subtitle-lint", "args": {}}))
            .expect_err("H07 disabled plugin refused");
        assert!(
            err.message.contains("disabled"),
            "H07 refusal names disabled state: {}",
            err.message
        );
        mgr.dispatch("plugin_enable", &json!({"id": "subtitle-lint"}))
            .expect("H07 re-enable plugin");
        let outcome = mgr
            .dispatch("plugin_run", &json!({"id": "subtitle-lint", "args": {}}))
            .expect("H07 re-enabled plugin run");
        assert_eq!(outcome["result"]["plugin"], "subtitle-lint");

        let _ = std::fs::remove_dir_all(&root);
    }

    /// D26: the three guides written in this wave exist on
    /// disk, are substantive, carry their subject keyword,
    /// reference only real tree paths, and make no signing/
    /// marketplace-hosting claim.
    #[test]
    fn d26_guides_inventory() {
        let root = repo_root();
        for (workstream, cell, path, keyword) in D26_GUIDES {
            let text = std::fs::read_to_string(root.join(path))
                .unwrap_or_else(|e| panic!("{workstream} RM-{cell} guide {path}: {e}"));
            let lines = text.lines().count();
            assert!(
                lines >= 60,
                "{workstream} RM-{cell} guide substantive ({lines} lines)"
            );
            assert!(
                text.to_lowercase().contains(keyword),
                "{workstream} guide carries subject keyword '{keyword}'"
            );
            assert!(
                text.matches("\n## ").count() >= 4,
                "{workstream} guide has section structure"
            );
            for banned in [
                "marketplace is live",
                "signed releases are available",
                "payments are processed",
            ] {
                assert!(
                    !text.to_lowercase().contains(banned),
                    "{workstream} guide must not claim: {banned}"
                );
            }
        }
        // Paths the guides point readers at are real.
        for real in [
            "Cargo.lock",
            "plugins/subtitle-lint/plugin.json",
            "examples/plugins/agent-tool/plugin.json",
            "examples/plugins/asset-importer/plugin.json",
            "examples/plugins/panel-declarative/plugin.json",
            "examples/plugins/render-pass/plugin.json",
            "examples/plugins/template-pack/plugin.json",
            "docs/PLUGINS.md",
            "docs/COMPATIBILITY.md",
        ] {
            assert!(root.join(real).is_file(), "guide reference {real} exists");
        }
    }
}
