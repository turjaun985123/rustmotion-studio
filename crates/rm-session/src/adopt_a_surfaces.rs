//! Adoption Wave 1, Domain A (Agentic Studio RM-2001..3000):
//! real-surface adoption for the w-a cells the fix-phase audit
//! (`docs/mega/fix-a-audit.md`) counted zero as invented-surface:
//! D29 CLI (x15), D45 API compatibility (x15), D41 plugin
//! boundary (x15), D28 template/preset (x12). Counting and
//! zeroed-cell reasons: `docs/mega/adopt-a-wave1.md`.
//!
//! What "real surface" means here, per dimension:
//! - D29: the shipped CLI verb is `rustmotion pack <kebab path>
//!   --args '<json>'` (`crates/rm-cli/src/cmdpack_cmd.rs`): it
//!   resolves the kebab path against `cmdpack_index::all_specs`
//!   and runs the command through `SessionManager::dispatch`.
//!   `rm-cli` depends on `rm-session`, so this crate cannot call
//!   the clap layer; the tests below execute exactly the
//!   resolution + dispatch the verb performs, with the verb's
//!   kebab path pinned per workstream. No verb is invented: a
//!   workstream with no genuine pack verb (A07 scene reasoning —
//!   `rustmotion world` bypasses session dispatch and calls
//!   `rm_core::world` directly) stays zero.
//! - D45: per-workstream pins of the real
//!   `registry::COMMAND_REGISTRY` rows (category, mutating,
//!   journaled, capability, approval, confirm arg) plus, for
//!   pack commands, the real `PackSpec` argument schema.
//!   [`registry_compat_problems`] is the executed compatibility
//!   check: a renamed/removed command or a drifted field or
//!   schema is a problem, never silently accepted.
//! - D41: hooks execute through the real plugin runtime — the
//!   Wave 5 subprocess host behind `plugin_run`
//!   (`rm-collab::plugins`), running the one shipped runnable
//!   plugin (`plugins/subtitle-lint`). `crates/rm-plugin` is a
//!   pure-logic SDK no crate depends on, and its example WASM
//!   modules do not exist, so manifest-model "hooks" are not
//!   counted; workstreams the subtitle-lint hook does not
//!   genuinely serve stay zero.
//! - D28: shipped template/preset content is loaded and used:
//!   `templates/*` manifests + instantiation through
//!   `templates_list` / `template_validate` /
//!   `template_instantiate`, the `skills/rustmotion-control`
//!   skill + control contract, and the rig control-rig presets.
//!   Workstreams with no shipped reusable content stay zero.

use crate::cmdpack_index;
use crate::registry::COMMAND_REGISTRY;

/// One adopted D29 cell: workstream, RM id, the shipped CLI
/// kebab path (`rustmotion pack <path...>`), and the session
/// command that path resolves to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliAdoption {
    pub workstream: &'static str,
    pub rm: &'static str,
    pub cli_path: &'static [&'static str],
    pub command: &'static str,
}

/// D29 adoptions (14 of 15; A07 RM-2329 stays zero — see module
/// docs). Every verb is distinct; each is executed in tests on
/// a subject tied to its workstream.
pub const D29_ADOPTIONS: &[CliAdoption] = &[
    CliAdoption {
        workstream: "A04",
        rm: "RM-2179",
        cli_path: &["editor-pack-palette", "inspect"],
        command: "editor_pack_palette_inspect",
    },
    CliAdoption {
        workstream: "A06",
        rm: "RM-2279",
        cli_path: &["render-pack-camera", "inspect"],
        command: "render_pack_camera_inspect",
    },
    CliAdoption {
        workstream: "A08",
        rm: "RM-2379",
        cli_path: &["rig-pack-retarget", "inspect"],
        command: "rig_pack_retarget_inspect",
    },
    CliAdoption {
        workstream: "A09",
        rm: "RM-2429",
        cli_path: &["proof-golden", "inspect"],
        command: "proof_golden_inspect",
    },
    CliAdoption {
        workstream: "A10",
        rm: "RM-2479",
        cli_path: &["pipeline-queue", "inspect"],
        command: "pipeline_queue_inspect",
    },
    CliAdoption {
        workstream: "A11",
        rm: "RM-2529",
        cli_path: &["proof-evidence", "inspect"],
        command: "proof_evidence_inspect",
    },
    CliAdoption {
        workstream: "A12",
        rm: "RM-2579",
        cli_path: &["security-grant", "apply"],
        command: "security_grant_apply",
    },
    CliAdoption {
        workstream: "A14",
        rm: "RM-2679",
        cli_path: &["proof-claim", "inspect"],
        command: "proof_claim_inspect",
    },
    CliAdoption {
        workstream: "A15",
        rm: "RM-2729",
        cli_path: &["pipeline-job", "inspect"],
        command: "pipeline_job_inspect",
    },
    CliAdoption {
        workstream: "A16",
        rm: "RM-2779",
        cli_path: &["perf-frame-budget", "inspect"],
        command: "perf_frame_budget_inspect",
    },
    CliAdoption {
        workstream: "A17",
        rm: "RM-2829",
        cli_path: &["trust-license", "inspect"],
        command: "trust_license_inspect",
    },
    CliAdoption {
        workstream: "A18",
        rm: "RM-2879",
        cli_path: &["production-schedule", "inspect"],
        command: "production_schedule_inspect",
    },
    CliAdoption {
        workstream: "A19",
        rm: "RM-2929",
        cli_path: &["production-bundle", "inspect"],
        command: "production_bundle_inspect",
    },
    CliAdoption {
        workstream: "A20",
        rm: "RM-2979",
        cli_path: &["plugin-manifest", "inspect"],
        command: "plugin_manifest_inspect",
    },
];

/// Resolve a `rustmotion pack` kebab path (or snake_case name)
/// to its session command, mirroring
/// `rm-cli::cmdpack_cmd::resolve_pack_command` over the same
/// spec table the CLI runner uses.
pub fn resolve_cli_path(path: &[&str]) -> Option<&'static str> {
    let specs = cmdpack_index::all_specs();
    if path.len() == 1 {
        if let Some(spec) = specs.iter().find(|s| s.name == path[0]) {
            return Some(spec.name);
        }
    }
    specs
        .iter()
        .find(|s| s.cli.len() == path.len() && s.cli.iter().zip(path.iter()).all(|(a, b)| a == b))
        .map(|s| s.name)
}

/// One pinned registry command for D45. `args` is the pinned
/// pack argument schema as `(name, json-schema type, required)`;
/// it is empty for non-pack commands, whose argument schema the
/// registry does not carry (the pin then covers the registry
/// fields only — stated, not papered over).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinnedCommand {
    pub name: &'static str,
    pub category: &'static str,
    pub mutating: bool,
    pub journaled: bool,
    pub capability: &'static str,
    pub approval: &'static str,
    pub confirm_arg: Option<&'static str>,
    pub args: &'static [(&'static str, &'static str, bool)],
}

#[allow(clippy::too_many_arguments)]
const fn pin(
    name: &'static str,
    category: &'static str,
    mutating: bool,
    journaled: bool,
    capability: &'static str,
    approval: &'static str,
    confirm_arg: Option<&'static str>,
    args: &'static [(&'static str, &'static str, bool)],
) -> PinnedCommand {
    PinnedCommand {
        name,
        category,
        mutating,
        journaled,
        capability,
        approval,
        confirm_arg,
        args,
    }
}

/// One adopted D45 cell: the registry surface the workstream's
/// agent code is written against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegistryPin {
    pub workstream: &'static str,
    pub rm: &'static str,
    pub commands: &'static [PinnedCommand],
}

/// D45 adoptions (15 of 15): real registry rows + pack schemas,
/// transcribed from `registry.rs` / `cmdpack_*.rs` at main
/// 86bc77d and compatibility-checked in tests.
pub const D45_PINS: &[RegistryPin] = &[
    RegistryPin {
        workstream: "A04",
        rm: "RM-2195",
        commands: &[
            pin(
                "editor_pack_palette_inspect",
                "editor",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("query", "string", true),
                    ("limit", "integer", false),
                    ("mutating_only", "boolean", false),
                ],
            ),
            pin(
                "edit_apply_batch",
                "edit",
                true,
                true,
                "write",
                "none",
                None,
                &[],
            ),
            pin(
                "security_action_inspect",
                "security",
                false,
                false,
                "read",
                "none",
                None,
                &[("actions", "array", true)],
            ),
        ],
    },
    RegistryPin {
        workstream: "A06",
        rm: "RM-2295",
        commands: &[
            pin(
                "render_pack_camera_inspect",
                "render",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("focal_mm", "number", true),
                    ("sensor_height_mm", "number", false),
                    ("aspect", "number", false),
                    ("subject_radius", "number", false),
                    ("subject_height_fraction", "number", false),
                ],
            ),
            pin(
                "viewport_pick",
                "viewport",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "node_bounds",
                "scene-graph",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "A07",
        rm: "RM-2345",
        commands: &[
            pin(
                "scene_summary",
                "project",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "scene_nodes",
                "scene-graph",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "node_query",
                "scene-graph",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "node_world_transform",
                "scene-graph",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "A08",
        rm: "RM-2395",
        commands: &[
            pin(
                "rig_inspect",
                "rig",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "rig_validate",
                "rig",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "rig_pack_retarget_inspect",
                "rig",
                false,
                false,
                "read",
                "none",
                None,
                &[("bones", "array", true)],
            ),
            pin(
                "rig_evaluate",
                "rig",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "A09",
        rm: "RM-2445",
        commands: &[
            pin(
                "preview_frame",
                "render",
                true,
                false,
                "export",
                "none",
                None,
                &[],
            ),
            pin(
                "frame_compare",
                "material",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "proof_golden_inspect",
                "proof",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("golden_hash", "string", true),
                    ("got_hash", "string", true),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "A10",
        rm: "RM-2495",
        commands: &[
            pin(
                "viewport_agent_presence",
                "viewport",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "pipeline_queue_inspect",
                "pipeline",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("priority", "string", false),
                    ("wait_minutes", "integer", true),
                ],
            ),
            pin("job_status", "job", false, false, "read", "none", None, &[]),
        ],
    },
    RegistryPin {
        workstream: "A11",
        rm: "RM-2545",
        commands: &[
            pin(
                "project_state",
                "project",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin("undo", "edit", true, true, "write", "none", None, &[]),
            pin(
                "proof_evidence_inspect",
                "proof",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("max_age_days", "integer", false),
                    ("ages_days", "array", false),
                    ("sha256", "array", false),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "A12",
        rm: "RM-2595",
        commands: &[
            pin(
                "approval_set",
                "collab",
                true,
                true,
                "write",
                "none",
                None,
                &[],
            ),
            pin(
                "approvals_list",
                "collab",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "security_grant_apply",
                "security",
                true,
                true,
                "write",
                "destructive",
                Some("confirm_grant"),
                &[
                    ("capability", "string", true),
                    ("path_prefix", "string", true),
                    ("confirm_grant", "boolean", false),
                ],
            ),
        ],
    },
    RegistryPin {
        workstream: "A14",
        rm: "RM-2695",
        commands: &[
            pin(
                "proof_claim_inspect",
                "proof",
                false,
                false,
                "read",
                "none",
                None,
                &[("claim_kind", "string", true), ("evidence", "array", false)],
            ),
            pin(
                "perf_profiles_inspect",
                "perf",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "animation_pose_hash",
                "animation",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "A15",
        rm: "RM-2745",
        commands: &[
            pin("job_events", "job", false, false, "read", "none", None, &[]),
            pin(
                "pipeline_job_inspect",
                "pipeline",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("kind", "string", true),
                    ("start_frame", "integer", false),
                    ("end_frame", "integer", false),
                    ("priority", "string", false),
                    ("tenant", "string", false),
                    ("project", "string", false),
                ],
            ),
            pin(
                "command_registry",
                "registry",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "A16",
        rm: "RM-2795",
        commands: &[
            pin(
                "project_validate",
                "project",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "visual_validate",
                "material",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "perf_frame_budget_inspect",
                "perf",
                false,
                false,
                "read",
                "none",
                None,
                &[("mode", "string", true), ("frame_ms", "number", false)],
            ),
        ],
    },
    RegistryPin {
        workstream: "A17",
        rm: "RM-2845",
        commands: &[
            pin(
                "asset_credits",
                "assets",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "trust_license_inspect",
                "trust",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("spdx_ids", "array", false),
                    ("expression", "string", false),
                ],
            ),
            pin(
                "asset_preflight",
                "assets",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "A18",
        rm: "RM-2895",
        commands: &[
            pin(
                "production_schedule_inspect",
                "production",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("total_frames", "integer", true),
                    ("workers", "integer", false),
                    ("chunk_frames", "integer", false),
                    ("failure_code", "string", false),
                ],
            ),
            pin(
                "pipeline_job_apply",
                "pipeline",
                true,
                false,
                "export",
                "expensive",
                None,
                &[
                    ("kind", "string", true),
                    ("start_frame", "integer", false),
                    ("end_frame", "integer", false),
                    ("priority", "string", false),
                    ("tenant", "string", false),
                    ("project", "string", false),
                ],
            ),
            pin(
                "finish_plan",
                "finishing",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "A19",
        rm: "RM-2945",
        commands: &[
            pin(
                "production_bundle_inspect",
                "production",
                false,
                false,
                "read",
                "none",
                None,
                &[("present_roles", "array", true)],
            ),
            pin(
                "review_report",
                "collab",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "asset_pack",
                "assets",
                true,
                false,
                "export",
                "final_delivery",
                None,
                &[],
            ),
        ],
    },
    RegistryPin {
        workstream: "A20",
        rm: "RM-2995",
        commands: &[
            pin(
                "plugin_manifest_inspect",
                "plugin",
                false,
                false,
                "read",
                "none",
                None,
                &[
                    ("id", "string", true),
                    ("kind", "string", true),
                    ("capabilities", "array", false),
                    ("version", "string", false),
                ],
            ),
            pin(
                "plugins_list",
                "plugin",
                false,
                false,
                "read",
                "none",
                None,
                &[],
            ),
            pin(
                "plugin_run",
                "plugin",
                true,
                false,
                "write",
                "destructive",
                None,
                &[],
            ),
        ],
    },
];

/// Compatibility check for D45 pins against the live registry
/// and pack spec tables. Empty means every pinned command still
/// exists with identical classification, confirm arg, and (for
/// pack commands) argument schema. A pin naming a command that
/// is not a pack command must carry an empty schema — inventing
/// one is reported, not accepted.
pub fn registry_compat_problems(pins: &[RegistryPin]) -> Vec<String> {
    let mut problems = Vec::new();
    for cell in pins {
        for pinned in cell.commands {
            let label = format!("{} {} {}", cell.workstream, cell.rm, pinned.name);
            let Some(row) = COMMAND_REGISTRY.iter().find(|c| c.name == pinned.name) else {
                problems.push(format!(
                    "{label}: not in COMMAND_REGISTRY (renamed/removed?)"
                ));
                continue;
            };
            if row.category != pinned.category {
                problems.push(format!(
                    "{label}: category {} != pinned {}",
                    row.category, pinned.category
                ));
            }
            if row.mutating != pinned.mutating {
                problems.push(format!(
                    "{label}: mutating {} != pinned {}",
                    row.mutating, pinned.mutating
                ));
            }
            if row.journaled != pinned.journaled {
                problems.push(format!(
                    "{label}: journaled {} != pinned {}",
                    row.journaled, pinned.journaled
                ));
            }
            if row.capability.as_str() != pinned.capability {
                problems.push(format!(
                    "{label}: capability {} != pinned {}",
                    row.capability.as_str(),
                    pinned.capability
                ));
            }
            if row.approval.as_str() != pinned.approval {
                problems.push(format!(
                    "{label}: approval {} != pinned {}",
                    row.approval.as_str(),
                    pinned.approval
                ));
            }
            if row.confirm_arg != pinned.confirm_arg {
                problems.push(format!(
                    "{label}: confirm_arg {:?} != pinned {:?}",
                    row.confirm_arg, pinned.confirm_arg
                ));
            }
            match cmdpack_index::spec_for(pinned.name) {
                Some(spec) => {
                    let live: Vec<(&str, &str, bool)> = spec
                        .args
                        .iter()
                        .map(|a| (a.name, a.kind.schema_type(), a.required))
                        .collect();
                    if live.as_slice() != pinned.args {
                        problems.push(format!(
                            "{label}: arg schema {live:?} != pinned {:?}",
                            pinned.args
                        ));
                    }
                    if spec.registry_row() != *row {
                        problems.push(format!("{label}: pack spec row drifted from registry row"));
                    }
                }
                None if !pinned.args.is_empty() => {
                    problems.push(format!("{label}: pinned arg schema for a non-pack command"));
                }
                None => {}
            }
        }
    }
    problems
}

/// RM ids counted by this module (D29 x14 + D45 x15 + D41 x4 +
/// D28 x8 = 41). Partition vs the fix-a audit zeroed pool is
/// asserted in tests and documented in
/// `docs/mega/adopt-a-wave1.md`.
pub const COUNTED_RM_IDS: &[&str] = &[
    // D29 CLI surface
    "RM-2179", "RM-2279", "RM-2379", "RM-2429", "RM-2479", "RM-2529", "RM-2579", "RM-2679",
    "RM-2729", "RM-2779", "RM-2829", "RM-2879", "RM-2929", "RM-2979",
    // D45 API compatibility
    "RM-2195", "RM-2295", "RM-2345", "RM-2395", "RM-2445", "RM-2495", "RM-2545", "RM-2595",
    "RM-2695", "RM-2745", "RM-2795", "RM-2845", "RM-2895", "RM-2945", "RM-2995",
    // D41 plugin boundary (subtitle-lint hook executed)
    "RM-2441", "RM-2591", "RM-2641", "RM-2791",
    // D28 template/preset (shipped content loaded/used)
    "RM-2078", "RM-2178", "RM-2328", "RM-2378", "RM-2628", "RM-2678", "RM-2778", "RM-2828",
];

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde_json::{json, Value};

    use super::*;
    use crate::{Capabilities, SessionConfig, SessionManager};

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn manager_at(root: PathBuf) -> SessionManager {
        let mut config = SessionConfig::new(root);
        config.force_fallback_adapter = true;
        SessionManager::new(config).expect("manager")
    }

    fn temp_root(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "rm-adopt-a-{tag}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp root");
        root
    }

    /// Execute one adopted CLI verb exactly as
    /// `rustmotion pack <path> --args '<json>'` does: resolve
    /// the kebab path, then `SessionManager::dispatch`.
    fn run_cli(mgr: &mut SessionManager, cell: &CliAdoption, args: Value) -> Value {
        let resolved = resolve_cli_path(cell.cli_path).unwrap_or_else(|| {
            panic!(
                "{} {} cli path {:?} resolves",
                cell.workstream, cell.rm, cell.cli_path
            )
        });
        assert_eq!(
            resolved, cell.command,
            "{} {} resolution",
            cell.workstream, cell.rm
        );
        mgr.dispatch(resolved, &args).unwrap_or_else(|e| {
            panic!("{} {} {} dispatch: {e}", cell.workstream, cell.rm, resolved)
        })
    }

    fn cell(workstream: &str) -> &'static CliAdoption {
        D29_ADOPTIONS
            .iter()
            .find(|c| c.workstream == workstream)
            .expect("adopted cell")
    }

    #[test]
    fn d29_cli_verbs_execute_on_workstream_subjects() {
        let mut mgr = manager_at(repo_root());

        // A04 typed command synthesis: a synthesized command name
        // is ranked against the real registry by the palette verb.
        let out = run_cli(
            &mut mgr,
            cell("A04"),
            json!({"query": "edit_apply_batch", "limit": 5}),
        );
        assert_eq!(out["command"], "editor_pack_palette_inspect");
        assert_eq!(
            out["report"]["results"][0]["command"], "edit_apply_batch",
            "A04 D29 top hit"
        );
        assert_eq!(
            out["report"]["results"][0]["mutating"], true,
            "A04 D29 classification echo"
        );

        // A06 visual grounding: fit a reference subject in frame.
        let out = run_cli(
            &mut mgr,
            cell("A06"),
            json!({"focal_mm": 35.0, "subject_radius": 1.2, "subject_height_fraction": 0.5}),
        );
        assert!(
            out["report"]["fov_y_deg"].as_f64().expect("fov") > 0.0,
            "A06 D29 fov"
        );
        assert!(
            out["report"]["fit_distance"].as_f64().expect("fit") > 0.0,
            "A06 D29 fit distance"
        );
        assert!(
            out["report"]["shot_scale"].is_string(),
            "A06 D29 shot scale"
        );

        // A08 rig reasoning: retarget roles for a source skeleton.
        let out = run_cli(
            &mut mgr,
            cell("A08"),
            json!({"bones": ["mixamorig:Hips", "LeftArm", "RightLeg"]}),
        );
        let bones = out["report"]["bones"].as_array().expect("bones");
        assert_eq!(bones.len(), 3, "A08 D29 bone count");
        assert!(
            bones.iter().any(|b| !b["role"].is_null()),
            "A08 D29 at least one retarget role detected: {bones:?}"
        );

        // A09 preview critique: golden drift of a preview frame.
        let out = run_cli(
            &mut mgr,
            cell("A09"),
            json!({"golden_hash": "0123456789abcdef", "got_hash": "0123456789abcdef"}),
        );
        assert_eq!(
            out["report"]["hamming_distance"], 0,
            "A09 D29 identical preview"
        );
        let out = run_cli(
            &mut mgr,
            cell("A09"),
            json!({"golden_hash": "0123456789abcdef", "got_hash": "0123456789abcdee"}),
        );
        assert_eq!(
            out["report"]["hamming_distance"], 1,
            "A09 D29 one-bit drift"
        );

        // A10 multi-agent coordination: queue aging for a waiting
        // agent job (starvation guard).
        let out = run_cli(
            &mut mgr,
            cell("A10"),
            json!({"priority": "low", "wait_minutes": 1000}),
        );
        assert!(
            out["report"]["effective_points"]
                .as_u64()
                .expect("effective")
                > out["report"]["base_points"].as_u64().expect("base"),
            "A10 D29 aging raises effective priority"
        );
        assert!(
            out["report"]["visibility_timeout_secs"]
                .as_u64()
                .expect("visibility")
                > 0
        );

        // A11 memory/continuity: checkpoint evidence freshness —
        // a 90-day-old memory against a 30-day limit is stale,
        // and its digest shape is judged.
        let out = run_cli(
            &mut mgr,
            cell("A11"),
            json!({"max_age_days": 30, "ages_days": [1, 90], "sha256": ["a".repeat(64)]}),
        );
        assert!(
            !out["report"]["age_problems"]
                .as_array()
                .expect("age problems")
                .is_empty(),
            "A11 D29 stale memory flagged"
        );
        assert_eq!(
            out["report"]["digests"][0]["well_formed"], true,
            "A11 D29 digest shape"
        );

        // A12 human approval: a capability grant refuses without
        // the human confirm argument, then dry-runs as an
        // unrecorded effect plan with it.
        let a12 = cell("A12");
        let resolved = resolve_cli_path(a12.cli_path).expect("A12 resolves");
        let err = mgr
            .dispatch(
                resolved,
                &json!({"capability": "write", "path_prefix": "assets"}),
            )
            .expect_err("A12 D29 grant without confirm refused");
        assert_eq!(err.code, "confirmation_required", "A12 D29 confirm gate");
        let out = run_cli(
            &mut mgr,
            a12,
            json!({"capability": "write", "path_prefix": "assets",
                   "confirm_grant": true, "dry_run": true}),
        );
        assert_eq!(
            out["effects"][0]["op"], "grant_capability",
            "A12 D29 effect plan"
        );
        assert_eq!(out["applied"], false, "A12 D29 dry run does not apply");
        assert_eq!(out["recorded"], false, "A12 D29 dry run not recorded");

        // A14 evaluation: evidence required for a compatibility
        // claim, none supplied yet.
        let out = run_cli(
            &mut mgr,
            cell("A14"),
            json!({"claim_kind": "compatibility", "evidence": []}),
        );
        assert_eq!(
            out["report"]["satisfied"], false,
            "A14 D29 unsatisfied claim"
        );
        assert!(
            !out["report"]["required_evidence"]
                .as_array()
                .expect("required")
                .is_empty(),
            "A14 D29 required evidence named"
        );

        // A15 observability: inspect a pipeline job's identity
        // and dedupe key (what an observer correlates on).
        let out = run_cli(
            &mut mgr,
            cell("A15"),
            json!({"kind": "render", "start_frame": 0, "end_frame": 90, "priority": "normal"}),
        );
        assert_eq!(
            out["report"]["job"]["frame_count"], 90,
            "A15 D29 frame count"
        );
        assert!(
            out["report"]["dedupe_key"]
                .as_str()
                .is_some_and(|k| !k.is_empty()),
            "A15 D29 dedupe key present"
        );

        // A16 QA triage: frame-budget verdict both ways.
        let out = run_cli(
            &mut mgr,
            cell("A16"),
            json!({"mode": "playback", "frame_ms": 1.0}),
        );
        assert_eq!(
            out["report"]["within_budget"], true,
            "A16 D29 fast frame passes"
        );
        let out = run_cli(
            &mut mgr,
            cell("A16"),
            json!({"mode": "playback", "frame_ms": 1000.0}),
        );
        assert_eq!(
            out["report"]["within_budget"], false,
            "A16 D29 slow frame triaged"
        );

        // A17 asset licensing: SPDX classification, unknown fails
        // closed (never "safe").
        let out = run_cli(
            &mut mgr,
            cell("A17"),
            json!({"spdx_ids": ["MIT", "Made-Up-1.0"]}),
        );
        assert_eq!(
            out["report"]["licenses"][0]["class"], "permissive",
            "A17 D29 MIT"
        );
        assert_eq!(
            out["report"]["licenses"][1]["class"], "unknown",
            "A17 D29 unknown licence"
        );

        // A18 production scheduling: chunk plan covers the job.
        let out = run_cli(
            &mut mgr,
            cell("A18"),
            json!({"total_frames": 300, "workers": 2}),
        );
        let covered: u64 = out["report"]["chunks"]
            .as_array()
            .expect("chunks")
            .iter()
            .map(|c| c["frame_count"].as_u64().expect("frame_count"))
            .sum();
        assert_eq!(covered, 300, "A18 D29 schedule covers all frames");

        // A19 handoff: bundle completeness for the receiving
        // agent — a lone project role is not a handoff.
        let out = run_cli(
            &mut mgr,
            cell("A19"),
            json!({"present_roles": ["project-source"]}),
        );
        assert_eq!(
            out["report"]["complete"], false,
            "A19 D29 incomplete bundle"
        );
        assert!(
            !out["report"]["missing_roles"]
                .as_array()
                .expect("missing")
                .is_empty(),
            "A19 D29 missing roles named"
        );

        // A20 skill packaging: validate the shipped template-pack
        // example manifest (loaded from the repo) through the
        // manifest verb; declared is not granted.
        let manifest_text =
            std::fs::read_to_string(repo_root().join("examples/plugins/template-pack/plugin.json"))
                .expect("template-pack manifest");
        let manifest: Value = serde_json::from_str(&manifest_text).expect("manifest json");
        let out = run_cli(
            &mut mgr,
            cell("A20"),
            json!({
                "id": manifest["id"],
                "kind": manifest["kind"],
                "version": manifest["version"],
                "capabilities": [],
            }),
        );
        assert_eq!(out["report"]["id"], manifest["id"], "A20 D29 manifest id");
        assert_eq!(
            out["report"]["granted"],
            json!([]),
            "A20 D29 nothing granted by declaration"
        );

        // Distinctness: no verb is reused across workstreams.
        let mut verbs: Vec<&str> = D29_ADOPTIONS.iter().map(|c| c.command).collect();
        verbs.sort_unstable();
        verbs.dedup();
        assert_eq!(verbs.len(), D29_ADOPTIONS.len(), "D29 verbs distinct");
        // Unknown paths do not resolve (no invented verbs).
        assert_eq!(resolve_cli_path(&["route-skill"]), None);
        assert_eq!(resolve_cli_path(&["agent-plan", "nope"]), None);
    }

    #[test]
    fn d45_registry_pins_are_compatible_and_live() {
        // The executed compatibility check over all 15 pins.
        assert_eq!(registry_compat_problems(D45_PINS), Vec::<String>::new());
        assert_eq!(D45_PINS.len(), 15, "D45 pins cover all zeroed workstreams");

        // Negative control: a drifted pin is reported, proving
        // the check can fail (renamed command + wrong capability).
        let drifted = [RegistryPin {
            workstream: "A04",
            rm: "RM-2195",
            commands: &[
                pin(
                    "edit_apply_batch",
                    "edit",
                    true,
                    true,
                    "read",
                    "none",
                    None,
                    &[],
                ),
                pin(
                    "command_that_was_removed",
                    "edit",
                    false,
                    false,
                    "read",
                    "none",
                    None,
                    &[],
                ),
            ],
        }];
        let problems = registry_compat_problems(&drifted);
        assert_eq!(problems.len(), 2, "drift reported: {problems:?}");

        // Live surface: the `command_registry` dispatch serves
        // every pinned name, and serialized rows carry the
        // pinned field names.
        let mut mgr = manager_at(repo_root());
        let out = mgr
            .dispatch("command_registry", &json!({}))
            .expect("registry dispatch");
        assert_eq!(
            out["count"].as_u64().expect("count") as usize,
            COMMAND_REGISTRY.len()
        );
        let live_names: Vec<&str> = out["commands"]
            .as_array()
            .expect("commands")
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        for cell in D45_PINS {
            for pinned in cell.commands {
                assert!(
                    live_names.contains(&pinned.name),
                    "{} {} {} served live",
                    cell.workstream,
                    cell.rm,
                    pinned.name
                );
            }
        }
        let row = &out["commands"][0];
        for key in [
            "name",
            "category",
            "mutating",
            "journaled",
            "capability",
            "approval",
            "description",
        ] {
            assert!(row.get(key).is_some(), "registry row carries {key}");
        }
    }

    /// Copy the fox-dialogue project + subtitle-lint plugin into
    /// a temp workspace (same fixture as the collab plugin test)
    /// so plugin side effects never land in the repo.
    fn plugin_workspace(tag: &str) -> (PathBuf, SessionManager) {
        let root = temp_root(tag);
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
        let mut mgr = manager_at(root.clone());
        mgr.dispatch("project_open", &json!({"path": "fox"}))
            .expect("open fox");
        (root, mgr)
    }

    #[test]
    fn d41_subtitle_lint_hook_executes_through_plugin_runtime() {
        let (root, mut mgr) = plugin_workspace("d41");

        // A16 QA triage (RM-2791): the hook lints the real cues
        // via its `subtitles_list` session callback.
        let out = mgr
            .dispatch(
                "plugin_run",
                &json!({"id": "subtitle-lint", "args": {"max_chars": 10}}),
            )
            .expect("A16 D41 plugin runs");
        assert_eq!(out["plugin_id"], "subtitle-lint");
        assert!(
            out["result"]["cues_checked"].as_u64().expect("cues") >= 4,
            "A16 D41 real cues checked"
        );
        let findings = out["result"]["findings"].as_array().expect("findings");
        assert!(!findings.is_empty(), "A16 D41 strict lint finds long cues");
        assert!(
            findings
                .iter()
                .all(|f| !f["problems"].as_array().expect("problems").is_empty()),
            "A16 D41 every finding names its problem"
        );

        // A09 preview critique (RM-2441): the critique verdict
        // flips with the threshold — lenient passes, strict fails.
        let lenient = mgr
            .dispatch(
                "plugin_run",
                &json!({"id": "subtitle-lint",
                        "args": {"max_chars": 10000, "max_chars_per_second": 10000.0}}),
            )
            .expect("A09 D41 lenient run");
        assert_eq!(
            lenient["result"]["ok"], true,
            "A09 D41 lenient critique passes"
        );
        let strict = mgr
            .dispatch(
                "plugin_run",
                &json!({"id": "subtitle-lint", "args": {"max_chars": 5}}),
            )
            .expect("A09 D41 strict run");
        assert_eq!(
            strict["result"]["ok"], false,
            "A09 D41 strict critique fails"
        );

        // A13 safety (RM-2641): the read-only plugin's write
        // callback is denied by the capability gate and nothing
        // is written.
        let out = mgr
            .dispatch(
                "plugin_run",
                &json!({"id": "subtitle-lint", "args": {"try_write": true}}),
            )
            .expect("A13 D41 plugin runs");
        assert_eq!(
            out["result"]["write_attempt"], "denied",
            "A13 D41 write denied"
        );
        assert_eq!(
            out["denied_calls"].as_array().expect("denied calls").len(),
            1,
            "A13 D41 one denied callback"
        );
        let comments = mgr.dispatch("comments_list", &json!({})).expect("comments");
        assert_eq!(
            comments["comments"].as_array().expect("comment list").len(),
            0,
            "A13 D41 denied write left no comment"
        );

        // A12 approval (RM-2591): without a write grant at the
        // host level the hook does not run at all.
        let mut config = SessionConfig::new(root.clone());
        config.capabilities = Capabilities::read_only();
        config.force_fallback_adapter = true;
        let mut read_only = SessionManager::new(config).expect("read-only manager");
        let err = read_only
            .dispatch("plugin_run", &json!({"id": "subtitle-lint"}))
            .expect_err("A12 D41 read-only host refuses plugin_run");
        assert_eq!(err.code, "capability_denied", "A12 D41 approval gate");

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Copy one shipped template into a temp workspace and
    /// instantiate it through the session dispatch.
    fn instantiate(tag: &str, template_id: &str, title: &str) -> (PathBuf, SessionManager, Value) {
        let root = temp_root(tag);
        let dest_template = root.join("templates").join(template_id);
        std::fs::create_dir_all(&dest_template).expect("template dir");
        for file in ["manifest.json", "project.ron"] {
            std::fs::copy(
                repo_root().join("templates").join(template_id).join(file),
                dest_template.join(file),
            )
            .expect("copy template file");
        }
        let mut mgr = manager_at(root.clone());
        let outcome = mgr
            .dispatch(
                "template_instantiate",
                &json!({"template_id": template_id, "dest": "scene-out",
                        "variables": {"title": title}}),
            )
            .expect("instantiate template");
        (root, mgr, outcome)
    }

    #[test]
    fn d28_shipped_template_content_loads_and_is_used() {
        let mut mgr = manager_at(repo_root());

        // A02 intent (RM-2078): the Bangla dialogue preset is the
        // shipped answer to a Bangla-dialogue intent; its real
        // manifest variables/defaults load through dispatch.
        let out = mgr
            .dispatch("templates_list", &json!({}))
            .expect("templates list");
        let templates = out["templates"].as_array().expect("templates");
        assert_eq!(templates.len(), 6, "A02 D28 six shipped templates");
        let dialogue = templates
            .iter()
            .find(|t| t["id"] == "dialogue-scene")
            .expect("dialogue-scene template");
        assert!(
            dialogue["description"]
                .as_str()
                .expect("description")
                .contains("Bangla"),
            "A02 D28 dialogue preset is Bangla-ready"
        );
        let variables: Vec<&str> = dialogue["variables"]
            .as_array()
            .expect("variables")
            .iter()
            .filter_map(|v| v["name"].as_str())
            .collect();
        assert_eq!(
            variables,
            ["title", "accent", "duration_frames"],
            "A02 D28 preset variables"
        );
        let validated = mgr
            .dispatch(
                "template_validate",
                &json!({"template_id": "dialogue-scene"}),
            )
            .expect("validate dialogue-scene");
        assert_eq!(
            validated["id"], "dialogue-scene",
            "A02 D28 preset validates"
        );

        // A04 command synthesis (RM-2178): every command the
        // shipped control contract tells an agent to synthesize
        // exists in the real registry.
        let contract = std::fs::read_to_string(
            repo_root().join("skills/rustmotion-control/references/control-contract.md"),
        )
        .expect("control contract");
        for command in [
            "project_open",
            "project_create",
            "project_close",
            "project_state",
            "project_validate",
            "project_save",
            "project_save_as",
            "scene_summary",
            "timeline_summary",
            "asset_list",
            "asset_inspect",
            "examples_list",
            "edit_apply",
            "edit_apply_batch",
            "undo",
            "redo",
            "selection_set",
            "playhead_set",
            "preview_frame",
            "preview_start",
            "preview_cancel",
            "render_frames",
            "export_mp4",
            "job_status",
            "job_cancel",
            "job_events",
            "subtitles_export",
            "audio_mix",
            "audio_analyze",
        ] {
            assert!(
                contract.contains(command),
                "A04 D28 contract names {command}"
            );
            assert!(
                COMMAND_REGISTRY.iter().any(|c| c.name == command),
                "A04 D28 {command} is a real registry command"
            );
        }

        // A08 rig reasoning (RM-2378): shipped control-rig presets
        // load with distinct control/IK structure.
        let biped = mgr
            .dispatch("rig_pack_control_inspect", &json!({"template": "biped"}))
            .expect("biped preset");
        let quadruped = mgr
            .dispatch(
                "rig_pack_control_inspect",
                &json!({"template": "quadruped"}),
            )
            .expect("quadruped preset");
        assert!(
            biped["report"]["control_count"]
                .as_u64()
                .expect("biped controls")
                > 0
        );
        assert!(
            quadruped["report"]["ik_chain_count"]
                .as_u64()
                .expect("quad IK")
                > 0
        );
        assert_ne!(
            biped["report"]["name"], quadruped["report"]["name"],
            "A08 D28 presets are distinct rigs"
        );

        // A13 safety (RM-2628): the shipped agent skill is loaded
        // as data and passes the untrusted-text scan an agent
        // would run before trusting template content.
        let skill = std::fs::read_to_string(repo_root().join("skills/rustmotion-control/SKILL.md"))
            .expect("skill file");
        assert!(
            skill.contains("name: rustmotion-control"),
            "A13 D28 skill identity"
        );
        let out = mgr
            .dispatch("agent_safety_inspect", &json!({"text": skill}))
            .expect("scan skill");
        assert_eq!(
            out["report"]["safe_as_data"], true,
            "A13 D28 skill safe as data"
        );
        assert_eq!(
            out["report"]["secret_shapes"], 0,
            "A13 D28 no secret shapes in skill"
        );

        // A14 evaluation (RM-2678): the whole shipped template
        // catalog evaluates valid in one dispatch.
        let out = mgr
            .dispatch("template_validate", &json!({}))
            .expect("validate all");
        assert_eq!(out["valid"], true, "A14 D28 catalog valid");
        let ids: Vec<&str> = out["templates"]
            .as_array()
            .expect("validated templates")
            .iter()
            .filter_map(|t| t["id"].as_str())
            .collect();
        assert_eq!(ids.len(), 6, "A14 D28 all templates evaluated");
        for expected in [
            "bangla-lesson",
            "dialogue-scene",
            "explainer-short",
            "product-scene",
            "social-clip",
            "title-sequence",
        ] {
            assert!(ids.contains(&expected), "A14 D28 {expected} in catalog");
        }

        // A17 licensing (RM-2828): every shipped template carries
        // a licence, and it classifies permissive.
        for template in templates {
            assert_eq!(
                template["license"], "MIT",
                "A17 D28 template licence declared"
            );
        }
        let out = mgr
            .dispatch("trust_license_inspect", &json!({"spdx_ids": ["MIT"]}))
            .expect("license inspect");
        assert_eq!(
            out["report"]["licenses"][0]["class"], "permissive",
            "A17 D28 MIT permissive"
        );

        // A07 scene reasoning (RM-2328): instantiate the explainer
        // preset and reason over the resulting real scene.
        let (root, mut mgr, outcome) = instantiate("d28-a07", "explainer-short", "Adoption");
        assert_eq!(
            outcome["template_id"], "explainer-short",
            "A07 D28 instantiated"
        );
        mgr.dispatch("project_open", &json!({"path": "scene-out"}))
            .expect("open instantiated");
        let summary = mgr
            .dispatch("scene_summary", &json!({}))
            .expect("scene summary");
        assert!(
            !summary["scenes"].as_array().expect("scenes").is_empty(),
            "A07 D28 instantiated scene present"
        );
        assert!(
            summary["duration_frames"].as_u64().expect("duration") > 0,
            "A07 D28 duration"
        );
        let _ = std::fs::remove_dir_all(&root);

        // A16 QA triage (RM-2778): instantiate the 9:16 social
        // preset and run the QA validation gate on it.
        let (root, mut mgr, outcome) = instantiate("d28-a16", "social-clip", "QA");
        assert_eq!(
            outcome["template_id"], "social-clip",
            "A16 D28 instantiated"
        );
        mgr.dispatch("project_open", &json!({"path": "scene-out"}))
            .expect("open instantiated");
        let report = mgr
            .dispatch("project_validate", &json!({}))
            .expect("validate project");
        assert_eq!(
            report["valid"], true,
            "A16 D28 instantiated preset passes QA: {report}"
        );
        assert_eq!(report["errors"], json!([]), "A16 D28 no QA errors");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn counted_ids_partition_against_fix_a_zeroed_pool() {
        // The w-a zeroed pool for the four dimensions in scope
        // (fix-a-audit.md): D29 x15 + D45 x15 + D41 x15 + D28 x12.
        let zeroed_pool: &[&str] = &[
            "RM-2179", "RM-2279", "RM-2329", "RM-2379", "RM-2429", "RM-2479", "RM-2529", "RM-2579",
            "RM-2679", "RM-2729", "RM-2779", "RM-2829", "RM-2879", "RM-2929", "RM-2979", "RM-2195",
            "RM-2295", "RM-2345", "RM-2395", "RM-2445", "RM-2495", "RM-2545", "RM-2595", "RM-2695",
            "RM-2745", "RM-2795", "RM-2845", "RM-2895", "RM-2945", "RM-2995", "RM-2091", "RM-2291",
            "RM-2341", "RM-2391", "RM-2441", "RM-2491", "RM-2541", "RM-2591", "RM-2641", "RM-2691",
            "RM-2741", "RM-2791", "RM-2841", "RM-2891", "RM-2941", "RM-2078", "RM-2178", "RM-2328",
            "RM-2378", "RM-2478", "RM-2528", "RM-2578", "RM-2628", "RM-2678", "RM-2728", "RM-2778",
            "RM-2828",
        ];
        assert_eq!(zeroed_pool.len(), 57);
        assert_eq!(COUNTED_RM_IDS.len(), 41);
        let mut counted: Vec<&str> = COUNTED_RM_IDS.to_vec();
        counted.sort_unstable();
        counted.dedup();
        assert_eq!(counted.len(), COUNTED_RM_IDS.len(), "counted ids unique");
        for id in COUNTED_RM_IDS {
            assert!(
                zeroed_pool.contains(id),
                "{id} was in the fix-a zeroed pool"
            );
        }
        // Tables agree with the counted list.
        for cell in D29_ADOPTIONS {
            assert!(COUNTED_RM_IDS.contains(&cell.rm), "{} counted", cell.rm);
        }
        for cell in D45_PINS {
            assert!(COUNTED_RM_IDS.contains(&cell.rm), "{} counted", cell.rm);
        }
    }
}
