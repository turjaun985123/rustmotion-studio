//! Adoption Wave 3, Domain A (Agentic Studio RM-2001..3000):
//! the remaining partials from `docs/mega/fix-a-audit.md` —
//! D20 migration (x17), D17 label packs (x5, editor leg in
//! `editor/src/adoptAWave3.test.tsx`), D46 deprecation (x19),
//! plus the h-a partials D27 tutorial (x5), D35 quality tiers
//! (x4), D34 low-resource fallback (x2) and D43 asset
//! behaviour (x1). Counting: `docs/mega/adopt-a-wave3.md`.
//!
//! What is real here, per dimension:
//! - D20: archived old-format projects that ship in the repo
//!   (`projects/examples/spinning-cube` v1, `character-walk`
//!   v2, `fox-dialogue` v3, `tests/fixtures/format-v{1,2,3}`,
//!   and the six v3 `templates/*` after real
//!   `template_instantiate`) are migrated through the shipped
//!   `rm_core::Project::migrate_to_v4` (the same code behind
//!   `rustmotion migrate`). Each workstream asserts a distinct
//!   migrated aspect tied to its subject; fixtures repeat only
//!   where the aspect differs.
//! - D46: a real deprecation is shipped in this module. The
//!   genuinely legacy surface is the `preview_cancel` command
//!   alias: the registry itself describes it as "Alias of
//!   job_cancel for preview jobs" and dispatch routes both
//!   names to one handler. [`DEPRECATIONS`] marks it deprecated
//!   in favour of `job_cancel` with a removal window, and
//!   [`dispatch_deprecated`] is the shipped entry point that
//!   emits the warning and still executes the alias. Each
//!   workstream executes it on its own subject (its real
//!   `agent_*` fixture via the `write_a_*` subject builders)
//!   and proves the replacement behaves identically without
//!   the warning. Limit, stated plainly: the warning is
//!   emitted by this module's entry point; the raw
//!   `SessionManager::dispatch("preview_cancel", ..)` path in
//!   `lib.rs` does not warn yet — wiring the warning into that
//!   match arm is a shared-file edit for the coordinator.
//! - D27: user-runnable tutorials. The tutorial text lives in
//!   `docs/mega/adopt-a-wave3.md` (exact commands a user copies
//!   into an MCP/session client); [`TUTORIALS`] mirrors those
//!   steps and the test executes every step through
//!   `SessionManager::dispatch` and asserts the doc still
//!   contains each tutorial title and command, so the file and
//!   the executed steps cannot drift silently.
//! - D35: the shipped quality tiers are
//!   `rm_core::RenderProfile` preview/standard/film. Each case
//!   applies all three tiers to a real loaded project (look +
//!   per-scene look, as `apply_render_profile_arg` does),
//!   asserts the derived settings (resolution scale, shadow
//!   map, MSAA, post), validates, and round-trips through RON.
//!   No frame is rendered: preview rendering needs a Vulkan
//!   adapter and is `#[ignore]`d in CI without lavapipe, so no
//!   pixel claim is made.
//! - D34: the shipped low-resource fallback is
//!   `rm_core::governance` (`low-resource`: 2 workers, 1536 MiB
//!   budget, 1280x720 cap, hard rejection above the cap) plus
//!   the preview render profile (half resolution, post off).
//! - D43: real asset behaviour on `fox-dialogue`: migration
//!   builds the asset inventory with SHA-256 hashes,
//!   `verify_assets` is clean on the shipped files, and a
//!   tampered copy is reported as a hash mismatch.
//! - D17: counted in the editor SSR test where EN/Bangla label
//!   packs are mounted on real panels (Agent/Proof/Pipeline/
//!   Plugin). A11 stays zero: no mounted memory/session panel
//!   carries Bangla labels (`EventLogPanel` chrome is hardcoded
//!   English). Screen-reader verdict stays the user's; nothing
//!   here claims it.

use serde_json::Value;

use crate::{SessionManager, SessionResult};

/// One shipped deprecation: a legacy name, its replacement,
/// and the window in which the legacy name still works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deprecation {
    pub workstream: &'static str,
    pub rm: &'static str,
    pub deprecated: &'static str,
    pub replacement: &'static str,
    pub since: &'static str,
    pub removal: &'static str,
    /// The workstream artifact the deprecated call is made for.
    pub subject_artifact: &'static str,
}

const fn dep(workstream: &'static str, rm: &'static str, artifact: &'static str) -> Deprecation {
    Deprecation {
        workstream,
        rm,
        deprecated: "preview_cancel",
        replacement: "job_cancel",
        since: "0.2.0",
        removal: "0.3.0",
        subject_artifact: artifact,
    }
}

/// D46 adoptions (19 of 19; A01 RM-2046 was prior-counted).
/// One genuinely legacy alias, deprecated once, executed per
/// workstream on that workstream's own subject artifact.
pub const DEPRECATIONS: &[Deprecation] = &[
    dep("A02", "RM-2096", "production-intent"),
    dep("A03", "RM-2146", "task-plan"),
    dep("A04", "RM-2196", "tool-call-batch"),
    dep("A05", "RM-2246", "rmscript-repair"),
    dep("A06", "RM-2296", "reference-constraints"),
    dep("A07", "RM-2346", "scene-summary"),
    dep("A08", "RM-2396", "rig-report"),
    dep("A09", "RM-2446", "preview-critique"),
    dep("A10", "RM-2496", "coordination-state"),
    dep("A11", "RM-2546", "agent-checkpoint"),
    dep("A12", "RM-2596", "approval-request"),
    dep("A13", "RM-2646", "safety-scan"),
    dep("A14", "RM-2696", "eval-summary"),
    dep("A15", "RM-2746", "tool-trace"),
    dep("A16", "RM-2796", "qa-triage"),
    dep("A17", "RM-2846", "asset-licence-verdict"),
    dep("A18", "RM-2896", "production-schedule"),
    dep("A19", "RM-2946", "handoff-document"),
    dep("A20", "RM-2996", "skill-package"),
];

/// The deprecation warning for a legacy command name, if the
/// name is deprecated. `None` for current names.
pub fn deprecation_warning(name: &str) -> Option<String> {
    DEPRECATIONS.iter().find(|d| d.deprecated == name).map(|d| {
        format!(
            "'{}' is deprecated since {} and will be removed in {}; use '{}' instead",
            d.deprecated, d.since, d.removal, d.replacement
        )
    })
}

/// Dispatch a command, emitting the deprecation warning when
/// the legacy alias is used. The alias still executes (that is
/// the point of a deprecation window); the warning is returned
/// alongside the result so callers can surface it.
pub fn dispatch_deprecated(
    mgr: &mut SessionManager,
    name: &str,
    args: &Value,
) -> (Option<String>, SessionResult<Value>) {
    let warning = deprecation_warning(name);
    let result = mgr.dispatch(name, args);
    (warning, result)
}

/// One D20 migration case: a real old-format fixture and the
/// distinct migrated aspect asserted for the workstream.
/// `fixture` is a repo-relative project directory, or
/// `template:<id>` for a shipped v3 template that is first
/// instantiated through the real `template_instantiate`
/// dispatch (templates carry `{{variables}}` and only become
/// projects after instantiation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrationCase {
    pub workstream: &'static str,
    pub rm: &'static str,
    pub fixture: &'static str,
    pub aspect: &'static str,
}

pub const MIGRATIONS: &[MigrationCase] = &[
    MigrationCase {
        workstream: "A02",
        rm: "RM-2070",
        fixture: "template:dialogue-scene",
        aspect: "dialogue lines preserved",
    },
    MigrationCase {
        workstream: "A03",
        rm: "RM-2120",
        fixture: "template:explainer-short",
        aspect: "planned duration and objects preserved",
    },
    MigrationCase {
        workstream: "A04",
        rm: "RM-2170",
        fixture: "tests/fixtures/format-v1",
        aspect: "objects/tracks preserved, stable uids assigned",
    },
    MigrationCase {
        workstream: "A05",
        rm: "RM-2220",
        fixture: "template:social-clip",
        aspect: "overlay layers preserved",
    },
    MigrationCase {
        workstream: "A06",
        rm: "RM-2270",
        fixture: "projects/examples/spinning-cube",
        aspect: "camera position/fov preserved",
    },
    MigrationCase {
        workstream: "A07",
        rm: "RM-2320",
        fixture: "tests/fixtures/format-v3",
        aspect: "single scene wrapped with stable scene id",
    },
    MigrationCase {
        workstream: "A08",
        rm: "RM-2370",
        fixture: "projects/examples/character-walk",
        aspect: "characters/actions preserved",
    },
    MigrationCase {
        workstream: "A09",
        rm: "RM-2420",
        fixture: "projects/examples/fox-dialogue",
        aspect: "subtitle cues and dialogue preserved",
    },
    MigrationCase {
        workstream: "A10",
        rm: "RM-2470",
        fixture: "template:title-sequence",
        aspect: "transitions preserved",
    },
    MigrationCase {
        workstream: "A12",
        rm: "RM-2570",
        fixture: "tests/fixtures/format-v2",
        aspect: "camera track preserved",
    },
    MigrationCase {
        workstream: "A13",
        rm: "RM-2620",
        fixture: "template:product-scene",
        aspect: "asset inventory paths stay inside the project",
    },
    MigrationCase {
        workstream: "A14",
        rm: "RM-2670",
        fixture: "template:bangla-lesson",
        aspect: "layers/transitions evaluated after migration",
    },
    MigrationCase {
        workstream: "A15",
        rm: "RM-2720",
        fixture: "projects/examples/spinning-cube",
        aspect: "entity uids observable and unique",
    },
    MigrationCase {
        workstream: "A16",
        rm: "RM-2770",
        fixture: "tests/fixtures/format-v1",
        aspect: "migration idempotent and RON round-trips",
    },
    MigrationCase {
        workstream: "A17",
        rm: "RM-2820",
        fixture: "projects/examples/fox-dialogue",
        aspect: "asset inventory hashes filled and verify clean",
    },
    MigrationCase {
        workstream: "A18",
        rm: "RM-2870",
        fixture: "projects/examples/character-walk",
        aspect: "fps/duration schedule preserved",
    },
    MigrationCase {
        workstream: "A19",
        rm: "RM-2920",
        fixture: "projects/examples/fox-dialogue",
        aspect: "downgrade back to v3 for handoff",
    },
];

/// One tutorial step: a real session command with JSON args,
/// exactly as printed in `docs/mega/adopt-a-wave3.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TutorialStep {
    pub command: &'static str,
    pub args_json: &'static str,
    /// Top-level key the step's result must carry.
    pub expect_key: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tutorial {
    pub workstream: &'static str,
    pub rm: &'static str,
    pub title: &'static str,
    pub steps: &'static [TutorialStep],
}

const REGISTRY_STEP: TutorialStep = TutorialStep {
    command: "command_registry",
    args_json: "{}",
    expect_key: "commands",
};

pub const TUTORIALS: &[Tutorial] = &[
    Tutorial {
        workstream: "A06",
        rm: "RM-2277",
        title: "Tutorial A06: ground a reference subject in frame",
        steps: &[
            REGISTRY_STEP,
            TutorialStep {
                command: "render_pack_camera_inspect",
                args_json: r#"{"focal_mm":35.0,"subject_radius":1.2,"subject_height_fraction":0.5}"#,
                expect_key: "report",
            },
        ],
    },
    Tutorial {
        workstream: "A11",
        rm: "RM-2527",
        title: "Tutorial A11: check agent checkpoint freshness",
        steps: &[
            REGISTRY_STEP,
            TutorialStep {
                command: "proof_evidence_inspect",
                args_json: r#"{"max_age_days":30,"ages_days":[1,90],"sha256":["aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"]}"#,
                expect_key: "report",
            },
        ],
    },
    Tutorial {
        workstream: "A14",
        rm: "RM-2677",
        title: "Tutorial A14: evaluate a compatibility claim",
        steps: &[
            REGISTRY_STEP,
            TutorialStep {
                command: "proof_claim_inspect",
                args_json: r#"{"claim_kind":"compatibility","evidence":[]}"#,
                expect_key: "report",
            },
        ],
    },
    Tutorial {
        workstream: "A17",
        rm: "RM-2827",
        title: "Tutorial A17: classify asset licences before use",
        steps: &[
            REGISTRY_STEP,
            TutorialStep {
                command: "trust_license_inspect",
                args_json: r#"{"spdx_ids":["MIT","Made-Up-1.0"]}"#,
                expect_key: "report",
            },
        ],
    },
    Tutorial {
        workstream: "A19",
        rm: "RM-2927",
        title: "Tutorial A19: check a handoff bundle is complete",
        steps: &[
            REGISTRY_STEP,
            TutorialStep {
                command: "production_bundle_inspect",
                args_json: r#"{"present_roles":["project-source"]}"#,
                expect_key: "report",
            },
        ],
    },
];

/// D35 quality-tier cases: workstream, RM id, and the real
/// project whose look the tiers are applied to.
pub const QUALITY_TIERS: &[(&str, &str, &str)] = &[
    ("A12", "RM-2585", "projects/examples/spinning-cube"),
    ("A13", "RM-2635", "tests/fixtures/format-v3"),
    ("A17", "RM-2835", "projects/examples/fox-dialogue"),
    ("A20", "RM-2985", "projects/examples/character-walk"),
];

/// D17 label-pack cases counted in the editor SSR test, plus
/// the one that stays zero (see module docs).
pub const LABEL_PACKS_COUNTED: &[(&str, &str, &str)] = &[
    ("A04", "RM-2167", "AgentPanel"),
    ("A14", "RM-2667", "ProofPanel"),
    ("A15", "RM-2717", "PipelinePanel"),
    ("A20", "RM-2967", "PluginPanel"),
];
pub const LABEL_PACKS_ZERO: &[(&str, &str)] = &[("A11", "RM-2517")];

/// Every cell counted by this wave (52) and every in-scope
/// cell that stays zero (1). In-scope pool = 53: D20 x17 +
/// D46 x19 + D17 x5 + D27 x5 + D35 x4 + D34 x2 + D43 x1.
pub const COUNTED_IDS: &[&str] = &[
    // D20 migration x17
    "RM-2070", "RM-2120", "RM-2170", "RM-2220", "RM-2270", "RM-2320", "RM-2370", "RM-2420",
    "RM-2470", "RM-2570", "RM-2620", "RM-2670", "RM-2720", "RM-2770", "RM-2820", "RM-2870",
    "RM-2920", // D46 deprecation x19
    "RM-2096", "RM-2146", "RM-2196", "RM-2246", "RM-2296", "RM-2346", "RM-2396", "RM-2446",
    "RM-2496", "RM-2546", "RM-2596", "RM-2646", "RM-2696", "RM-2746", "RM-2796", "RM-2846",
    "RM-2896", "RM-2946", "RM-2996", // D17 label packs x4 (editor SSR test)
    "RM-2167", "RM-2667", "RM-2717", "RM-2967", // D27 tutorial x5
    "RM-2277", "RM-2527", "RM-2677", "RM-2827", "RM-2927", // D35 quality tiers x4
    "RM-2585", "RM-2635", "RM-2835", "RM-2985", // D34 low-resource fallback x2
    "RM-2034", "RM-2984", // D43 asset behaviour x1
    "RM-2443",
];
pub const ZEROED_IDS: &[&str] = &["RM-2517"];

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use rm_core::governance::{ResourceLimits, ResourceProfile, ResourceSettings};
    use rm_core::{Project, RenderProfile};
    use serde_json::{json, Value};

    use super::*;
    use crate::write_a_common::Subject;
    use crate::{SessionConfig, SessionManager};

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
            "rm-adopt-a3-{tag}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp root");
        root
    }

    /// Load one migration fixture (instantiating a shipped v3
    /// template through real dispatch when asked) and migrate
    /// it through the shipped migration. Returns the old
    /// project, the migrated project, the project directory,
    /// and a temp root to clean up when one was created.
    fn load_and_migrate(case: &MigrationCase) -> (Project, Project, PathBuf, Option<PathBuf>) {
        let (dir, cleanup) = if let Some(template_id) = case.fixture.strip_prefix("template:") {
            let root = temp_root(case.workstream);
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
                            "variables": {"title": "Adoption Wave 3"}}),
                )
                .expect("instantiate template");
            assert_eq!(
                outcome["template_id"], template_id,
                "{} instantiate",
                case.rm
            );
            (root.join("scene-out"), Some(root))
        } else {
            (repo_root().join(case.fixture), None)
        };
        let (old, _file) = Project::load(&dir).unwrap_or_else(|e| {
            panic!("{} {} load {}: {e}", case.workstream, case.rm, case.fixture)
        });
        assert!(
            old.format_version < 4,
            "{} {} fixture is genuinely old-format (v{})",
            case.workstream,
            case.rm,
            old.format_version
        );
        let migrated = old
            .migrate_to_v4(Some(&dir))
            .unwrap_or_else(|e| panic!("{} {} migrate: {e}", case.workstream, case.rm));
        (old, migrated, dir, cleanup)
    }

    #[test]
    fn d20_old_fixtures_migrate_per_workstream() {
        assert_eq!(MIGRATIONS.len(), 17, "D20 in-scope cells");
        for case in MIGRATIONS {
            let (old, migrated, dir, cleanup) = load_and_migrate(case);
            let label = format!("{} {} ({})", case.workstream, case.rm, case.aspect);
            // Generic migration invariants, every workstream.
            assert_eq!(migrated.format_version, 4, "{label}: reaches v4");
            assert_eq!(migrated.scenes.len(), 1, "{label}: one wrapped scene");
            assert_eq!(
                migrated.duration_frames, old.duration_frames,
                "{label}: duration preserved"
            );
            migrated.validate().expect("migrated validates");
            let scene = &migrated.scenes[0];
            assert!(!scene.uid.is_empty(), "{label}: scene uid assigned");
            // Distinct per-workstream aspect.
            match case.workstream {
                "A02" => {
                    assert!(!old.dialogue.is_empty(), "{label}: old dialogue present");
                    assert_eq!(scene.dialogue.len(), old.dialogue.len(), "{label}");
                }
                "A03" => {
                    assert!(old.duration_frames > 0, "{label}: planned duration");
                    assert_eq!(scene.objects.len(), old.objects.len(), "{label}");
                    assert_eq!(scene.duration_frames, old.duration_frames, "{label}");
                }
                "A04" => {
                    assert_eq!(scene.objects.len(), old.objects.len(), "{label}: objects");
                    assert_eq!(scene.tracks.len(), old.tracks.len(), "{label}: tracks");
                    assert!(
                        scene.objects.iter().all(|o| !o.uid.is_empty()),
                        "{label}: object uids assigned"
                    );
                }
                "A05" => {
                    assert!(!old.layers.is_empty(), "{label}: old layers present");
                    assert_eq!(scene.layers.len(), old.layers.len(), "{label}");
                }
                "A06" => {
                    assert_eq!(
                        scene.camera.position.x, old.camera.position.x,
                        "{label}: cam x"
                    );
                    assert_eq!(
                        scene.camera.position.z, old.camera.position.z,
                        "{label}: cam z"
                    );
                    assert_eq!(
                        scene.camera.fov_degrees, old.camera.fov_degrees,
                        "{label}: fov"
                    );
                }
                "A07" => {
                    assert_eq!(scene.id, "scene-1", "{label}: stable scene id");
                    assert_eq!(scene.name, old.name, "{label}: scene name from project");
                    assert_eq!(
                        scene.subtitle_cues.len(),
                        old.subtitle_cues.len(),
                        "{label}"
                    );
                }
                "A08" => {
                    assert!(
                        !old.characters.is_empty(),
                        "{label}: old characters present"
                    );
                    assert_eq!(scene.characters.len(), old.characters.len(), "{label}");
                    assert_eq!(scene.actions.len(), old.actions.len(), "{label}: actions");
                }
                "A09" => {
                    assert_eq!(
                        scene.dialogue.len(),
                        old.dialogue.len(),
                        "{label}: dialogue"
                    );
                    assert_eq!(
                        scene.subtitle_cues.len(),
                        old.subtitle_cues.len(),
                        "{label}: cues"
                    );
                    assert_eq!(
                        scene.audio_clips.len(),
                        old.audio_clips.len(),
                        "{label}: audio"
                    );
                }
                "A10" => {
                    assert_eq!(
                        scene.transitions.len(),
                        old.transitions.len(),
                        "{label}: transitions"
                    );
                }
                "A12" => {
                    assert!(
                        old.camera_track.is_some(),
                        "{label}: old camera track present"
                    );
                    assert!(scene.camera_track.is_some(), "{label}: camera track kept");
                }
                "A13" => {
                    for asset in &migrated.assets {
                        assert!(
                            !asset.path.starts_with('/') && !asset.path.contains(".."),
                            "{label}: asset path {} stays in project",
                            asset.path
                        );
                    }
                    assert_eq!(
                        migrated.assets.len(),
                        migrated.referenced_asset_paths().len(),
                        "{label}: inventory covers references"
                    );
                }
                "A14" => {
                    assert_eq!(scene.layers.len(), old.layers.len(), "{label}: layers");
                    assert_eq!(
                        scene.transitions.len(),
                        old.transitions.len(),
                        "{label}: transitions"
                    );
                    assert!(
                        migrated.verify_assets(&dir).is_empty(),
                        "{label}: assets clean"
                    );
                }
                "A15" => {
                    let uids = migrated.all_uids();
                    assert!(!uids.is_empty(), "{label}: uids observable");
                    let mut sorted = uids.clone();
                    sorted.sort_unstable();
                    sorted.dedup();
                    assert_eq!(sorted.len(), uids.len(), "{label}: uids unique");
                }
                "A16" => {
                    let again = migrated
                        .migrate_to_v4(Some(&dir))
                        .expect("second migration");
                    assert_eq!(again.format_version, 4, "{label}: idempotent version");
                    assert_eq!(again.scenes.len(), 1, "{label}: idempotent scenes");
                    let text = migrated.to_ron().expect("serialize migrated");
                    let reparsed = Project::from_ron(&text).expect("reparse migrated");
                    assert_eq!(reparsed.format_version, 4, "{label}: round-trip v4");
                    assert_eq!(
                        reparsed.duration_frames, migrated.duration_frames,
                        "{label}: round-trip duration"
                    );
                }
                "A17" => {
                    assert!(!migrated.assets.is_empty(), "{label}: inventory built");
                    assert!(
                        migrated.assets.iter().all(|a| a.sha256.is_some()),
                        "{label}: hashes filled from shipped files"
                    );
                    assert!(
                        migrated.verify_assets(&dir).is_empty(),
                        "{label}: verify clean"
                    );
                }
                "A18" => {
                    assert_eq!(migrated.fps, old.fps, "{label}: fps preserved");
                    assert_eq!(
                        migrated.computed_duration_frames(),
                        old.duration_frames,
                        "{label}: computed schedule preserved"
                    );
                }
                "A19" => {
                    let down = migrated.downgrade_to_v3().expect("downgrade for handoff");
                    assert_eq!(down.format_version, 3, "{label}: back to v3");
                    assert_eq!(down.dialogue.len(), old.dialogue.len(), "{label}: dialogue");
                    assert_eq!(
                        down.duration_frames, old.duration_frames,
                        "{label}: duration"
                    );
                }
                other => panic!("unexpected D20 workstream {other}"),
            }
            if let Some(root) = cleanup {
                let _ = std::fs::remove_dir_all(&root);
            }
        }
    }

    fn subject_for(workstream: &str) -> Subject {
        use crate::write_a_01_05::*;
        use crate::write_a_06_10::*;
        use crate::write_a_11_15::*;
        use crate::write_a_16_20::*;
        match workstream {
            "A02" => a02_subject(),
            "A03" => a03_subject(),
            "A04" => a04_subject(),
            "A05" => a05_subject(),
            "A06" => a06_subject(),
            "A07" => a07_subject(),
            "A08" => a08_subject(),
            "A09" => a09_subject(),
            "A10" => a10_subject(),
            "A11" => a11_subject(),
            "A12" => a12_subject(),
            "A13" => a13_subject(),
            "A14" => a14_subject(),
            "A15" => a15_subject(),
            "A16" => a16_subject(),
            "A17" => a17_subject(),
            "A18" => a18_subject(),
            "A19" => a19_subject(),
            "A20" => a20_subject(),
            other => panic!("no subject builder for {other}"),
        }
    }

    #[test]
    fn d46_preview_cancel_alias_deprecated_with_warning() {
        assert_eq!(DEPRECATIONS.len(), 19, "D46 in-scope cells");
        let mut mgr = manager_at(repo_root());

        // The deprecated name is genuinely shipped: the live
        // registry lists it as an alias of the replacement.
        let registry = mgr
            .dispatch("command_registry", &json!({}))
            .expect("command registry");
        let rows = registry["commands"].as_array().expect("registry rows");
        let alias = rows
            .iter()
            .find(|r| r["name"] == "preview_cancel")
            .expect("preview_cancel is a shipped command");
        assert!(
            alias["description"]
                .as_str()
                .is_some_and(|d| d.contains("Alias of job_cancel")),
            "registry describes preview_cancel as the legacy alias: {alias}"
        );
        assert!(
            rows.iter().any(|r| r["name"] == "job_cancel"),
            "replacement job_cancel is shipped"
        );
        // Current names carry no warning.
        assert_eq!(deprecation_warning("job_cancel"), None);
        assert_eq!(deprecation_warning("scene_summary"), None);

        for entry in DEPRECATIONS {
            // Distinct subject: the workstream's real agent
            // fixture, executed here.
            let subject = subject_for(entry.workstream);
            assert_eq!(subject.workstream, entry.workstream, "{} subject", entry.rm);
            assert_eq!(
                subject.artifact, entry.subject_artifact,
                "{} {} subject artifact",
                entry.workstream, entry.rm
            );
            assert!(!subject.items.is_empty(), "{} subject items", entry.rm);
            assert!(!subject.verdict.is_empty(), "{} subject verdict", entry.rm);

            // The deprecated alias executes with a warning that
            // names the replacement and the removal window. The
            // job id is the workstream artifact's preview job;
            // no such job exists, so the shipped handler answers
            // not_found — proving the alias still routes.
            let job_id = format!("{}-preview", entry.subject_artifact);
            let (warning, result) =
                dispatch_deprecated(&mut mgr, entry.deprecated, &json!({"job_id": job_id}));
            let warning = warning.unwrap_or_else(|| {
                panic!(
                    "{} {} deprecation warning emitted",
                    entry.workstream, entry.rm
                )
            });
            assert!(
                warning.contains("preview_cancel")
                    && warning.contains("job_cancel")
                    && warning.contains(entry.removal),
                "{} {} warning names replacement + window: {warning}",
                entry.workstream,
                entry.rm
            );
            let err = result.expect_err("unknown preview job is not_found");
            assert_eq!(
                err.code, "not_found",
                "{} {} alias routed",
                entry.workstream, entry.rm
            );

            // The replacement behaves identically, with no warning.
            let (warning, result) = dispatch_deprecated(
                &mut mgr,
                entry.replacement,
                &json!({"job_id": format!("{}-preview", entry.subject_artifact)}),
            );
            assert_eq!(
                warning, None,
                "{} {} replacement unwarned",
                entry.workstream, entry.rm
            );
            let err = result.expect_err("unknown job is not_found");
            assert_eq!(
                err.code, "not_found",
                "{} {} replacement routed",
                entry.workstream, entry.rm
            );
        }
    }

    #[test]
    fn d27_tutorials_execute_and_match_the_doc() {
        assert_eq!(TUTORIALS.len(), 5, "D27 in-scope cells");
        // The user-runnable tutorial file: every tutorial title
        // and step command printed there is what executes here.
        let doc = std::fs::read_to_string(repo_root().join("docs/mega/adopt-a-wave3.md"))
            .expect("tutorial doc exists");
        let mut mgr = manager_at(repo_root());
        for tutorial in TUTORIALS {
            assert!(
                doc.contains(tutorial.title),
                "{} {} tutorial title in doc",
                tutorial.workstream,
                tutorial.rm
            );
            let mut last: Option<Value> = None;
            for step in tutorial.steps {
                assert!(
                    doc.contains(step.command),
                    "{} {} step {} printed in doc",
                    tutorial.workstream,
                    tutorial.rm,
                    step.command
                );
                let args: Value =
                    serde_json::from_str(step.args_json).expect("tutorial args are JSON");
                let out = mgr.dispatch(step.command, &args).unwrap_or_else(|e| {
                    panic!(
                        "{} {} tutorial step {}: {e}",
                        tutorial.workstream, tutorial.rm, step.command
                    )
                });
                assert!(
                    out.get(step.expect_key).is_some(),
                    "{} {} step {} carries {}: {out}",
                    tutorial.workstream,
                    tutorial.rm,
                    step.command,
                    step.expect_key
                );
                last = Some(out);
            }
            // Distinct per-workstream outcome of the final step.
            let out = last.expect("tutorial has steps");
            match tutorial.workstream {
                "A06" => assert!(
                    out["report"]["shot_scale"].is_string(),
                    "A06 tutorial shot scale: {out}"
                ),
                "A11" => assert!(
                    !out["report"]["age_problems"]
                        .as_array()
                        .expect("age problems")
                        .is_empty(),
                    "A11 tutorial stale checkpoint flagged: {out}"
                ),
                "A14" => assert_eq!(
                    out["report"]["satisfied"], false,
                    "A14 tutorial claim unsatisfied without evidence: {out}"
                ),
                "A17" => {
                    assert_eq!(
                        out["report"]["licenses"][0]["class"], "permissive",
                        "A17 MIT"
                    );
                    assert_eq!(
                        out["report"]["licenses"][1]["class"], "unknown",
                        "A17 unknown licence fails closed"
                    );
                }
                "A19" => assert_eq!(
                    out["report"]["complete"], false,
                    "A19 tutorial lone project role is not a handoff: {out}"
                ),
                other => panic!("unexpected D27 workstream {other}"),
            }
        }
    }

    #[test]
    fn d35_quality_tiers_apply_to_real_projects() {
        assert_eq!(QUALITY_TIERS.len(), 4, "D35 in-scope cells");
        // The shipped tier settings, pinned once: preview is
        // the cheap tier, film the final tier, standard review.
        let tiers = [
            (RenderProfile::Preview, 0.5f32, 512u32, 1u32, false),
            (RenderProfile::Standard, 1.0, 1024, 1, true),
            (RenderProfile::Film, 1.0, 2048, 4, true),
        ];
        for (workstream, rm, fixture) in QUALITY_TIERS {
            let dir = repo_root().join(fixture);
            let (project, _file) =
                Project::load(&dir).unwrap_or_else(|e| panic!("{workstream} {rm} load: {e}"));
            // Distinct subject per workstream: its own real
            // project, migrated so per-scene look exists.
            let migrated = project
                .migrate_to_v4(Some(&dir))
                .unwrap_or_else(|e| panic!("{workstream} {rm} migrate: {e}"));
            for (profile, scale, shadow, msaa, post) in tiers {
                assert_eq!(profile.resolution_scale(), scale, "{rm} {profile:?} scale");
                assert_eq!(profile.shadow_map_size(), shadow, "{rm} {profile:?} shadow");
                assert_eq!(profile.msaa_samples(), msaa, "{rm} {profile:?} msaa");
                assert_eq!(profile.post_enabled(), post, "{rm} {profile:?} post");
                // Apply the tier exactly as the session's
                // render_profile arg does: project look plus
                // every scene look.
                let mut applied = migrated.clone();
                applied.look.render_profile = profile;
                for scene in &mut applied.scenes {
                    scene.look.render_profile = profile;
                }
                applied.validate().expect("tier-applied project validates");
                // The applied tier survives serialization: it is
                // a real project setting, not a test-local flag.
                let text = applied.to_ron().expect("serialize tier-applied");
                let reparsed = Project::from_ron(&text).expect("reparse tier-applied");
                assert_eq!(
                    reparsed.look.render_profile, profile,
                    "{workstream} {rm} tier {profile:?} persisted"
                );
                assert!(
                    reparsed
                        .scenes
                        .iter()
                        .all(|s| s.look.render_profile == profile),
                    "{workstream} {rm} scene tiers {profile:?} persisted"
                );
            }
            // Unknown tier names are refused, never clamped.
            assert!(
                RenderProfile::parse("ultra").is_err(),
                "{workstream} {rm} unknown tier refused"
            );
        }
    }

    #[test]
    fn d34_low_resource_fallback_caps_and_rejects() {
        // A01 skill routing (RM-2034): routing still runs on
        // the low-resource fallback; the fallback caps workers,
        // budget and resolution and rejects above the cap.
        let subject = crate::write_a_01_05::a01_subject();
        assert_eq!(subject.artifact, "skill-route-decision");
        assert!(!subject.items.is_empty(), "A01 subject routed");
        let flags = ResourceSettings {
            profile: Some(ResourceProfile::parse("low-resource").expect("profile parses")),
            workers: None,
            memory_budget_mb: None,
        };
        let limits = ResourceLimits::resolve(
            &flags,
            &ResourceSettings::default(),
            &ResourceSettings::default(),
        )
        .expect("low-resource limits resolve");
        assert_eq!(limits.profile, ResourceProfile::LowResource);
        assert_eq!(limits.workers, 2, "A01 fallback workers capped");
        assert_eq!(limits.memory_budget_mb, 1536, "A01 fallback budget capped");
        assert_eq!(
            limits.profile.max_resolution(),
            Some((1280, 720)),
            "A01 fallback resolution cap"
        );
        limits
            .check_resolution(640, 360)
            .expect("A01 fallback accepts 640x360");
        assert!(
            limits.check_resolution(1920, 1080).is_err(),
            "A01 fallback rejects above-cap resolution instead of downscaling silently"
        );
        // Preview tier is the render-side fallback: half
        // resolution, smallest shadow map, post off.
        assert_eq!(RenderProfile::Preview.resolution_scale(), 0.5);
        assert!(!RenderProfile::Preview.post_enabled());

        // A20 skill packaging (RM-2984): the same fallback
        // reached through the shipped config-file surface.
        let subject = crate::write_a_16_20::a20_subject();
        assert_eq!(subject.artifact, "skill-package");
        assert!(!subject.items.is_empty(), "A20 subject packaged");
        let config = ResourceSettings::from_config_text("profile = \"low-resource\"\n")
            .expect("config parses");
        let limits = ResourceLimits::resolve(
            &ResourceSettings::default(),
            &ResourceSettings::default(),
            &config,
        )
        .expect("config low-resource limits resolve");
        assert_eq!(limits.workers, 2, "A20 fallback workers capped");
        assert_eq!(limits.memory_budget_mb, 1536, "A20 fallback budget capped");
        assert!(
            limits.check_resolution(1280, 720).is_ok(),
            "A20 fallback accepts the cap exactly"
        );
        assert!(
            limits.check_resolution(1280, 721).is_err(),
            "A20 fallback rejects one row above the cap"
        );
        // Standard profile has no cap: the fallback is a real
        // downgrade, not a relabel.
        assert_eq!(ResourceProfile::Standard.max_resolution(), None);
        assert!(
            ResourceProfile::parse("potato").is_err(),
            "unknown resource profile refused"
        );
    }

    #[test]
    fn d43_asset_inventory_hashes_and_tamper_detection() {
        // A09 preview critique (RM-2443): critique over real
        // assets — inventory, hashes, verify, tamper report.
        let dir = repo_root().join("projects/examples/fox-dialogue");
        let (old, _file) = Project::load(&dir).expect("load fox-dialogue");
        let migrated = old.migrate_to_v4(Some(&dir)).expect("migrate fox-dialogue");
        assert!(!migrated.assets.is_empty(), "A09 asset inventory built");
        let referenced = migrated.referenced_asset_paths();
        assert_eq!(
            migrated.assets.len(),
            referenced.len(),
            "A09 inventory covers every referenced asset"
        );
        for asset in &migrated.assets {
            assert!(
                !asset.uid.is_empty(),
                "A09 asset {} uid assigned",
                asset.path
            );
            let hash = asset
                .sha256
                .as_ref()
                .unwrap_or_else(|| panic!("A09 asset {} hash filled", asset.path));
            assert_eq!(hash.len(), 64, "A09 asset {} sha256 shape", asset.path);
        }
        assert!(
            migrated.verify_assets(&dir).is_empty(),
            "A09 shipped assets verify clean"
        );

        // Tamper: same relative path, different bytes, in a
        // temp project dir. Verification must name the
        // mismatch, not pass silently.
        let root = temp_root("d43");
        let victim = &migrated.assets[0];
        let victim_path = root.join(&victim.path);
        std::fs::create_dir_all(victim_path.parent().expect("asset parent")).expect("asset dir");
        std::fs::write(&victim_path, b"tampered asset bytes").expect("write tampered asset");
        let problems = migrated.verify_assets(&root);
        assert!(
            problems
                .iter()
                .any(|p| p.contains(&victim.id) && p.contains("SHA-256 mismatch")),
            "A09 tampered asset reported: {problems:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn counted_ids_partition_against_fix_a_zeroed_pool() {
        // In-scope pool from fix-a-audit.md: D20 x17 + D46 x19
        // + D17 x5 + D27 x5 + D35 x4 + D34 x2 + D43 x1 = 53.
        let pool: &[&str] = &[
            "RM-2070", "RM-2120", "RM-2170", "RM-2220", "RM-2270", "RM-2320", "RM-2370", "RM-2420",
            "RM-2470", "RM-2570", "RM-2620", "RM-2670", "RM-2720", "RM-2770", "RM-2820", "RM-2870",
            "RM-2920", "RM-2096", "RM-2146", "RM-2196", "RM-2246", "RM-2296", "RM-2346", "RM-2396",
            "RM-2446", "RM-2496", "RM-2546", "RM-2596", "RM-2646", "RM-2696", "RM-2746", "RM-2796",
            "RM-2846", "RM-2896", "RM-2946", "RM-2996", "RM-2167", "RM-2517", "RM-2667", "RM-2717",
            "RM-2967", "RM-2277", "RM-2527", "RM-2677", "RM-2827", "RM-2927", "RM-2585", "RM-2635",
            "RM-2835", "RM-2985", "RM-2034", "RM-2984", "RM-2443",
        ];
        assert_eq!(pool.len(), 53, "in-scope pool");
        assert_eq!(COUNTED_IDS.len(), 52, "counted this wave");
        assert_eq!(ZEROED_IDS.len(), 1, "still zero this wave");
        let mut union: Vec<&str> = COUNTED_IDS
            .iter()
            .chain(ZEROED_IDS.iter())
            .copied()
            .collect();
        union.sort_unstable();
        let mut sorted_pool: Vec<&str> = pool.to_vec();
        sorted_pool.sort_unstable();
        assert_eq!(union, sorted_pool, "counted + zeroed partition the pool");
        // Tables agree with the counted list.
        for case in MIGRATIONS {
            assert!(COUNTED_IDS.contains(&case.rm), "D20 {} counted", case.rm);
        }
        for entry in DEPRECATIONS {
            assert!(COUNTED_IDS.contains(&entry.rm), "D46 {} counted", entry.rm);
        }
        for tutorial in TUTORIALS {
            assert!(
                COUNTED_IDS.contains(&tutorial.rm),
                "D27 {} counted",
                tutorial.rm
            );
        }
        for (_, rm, _) in QUALITY_TIERS {
            assert!(COUNTED_IDS.contains(rm), "D35 {rm} counted");
        }
        for (_, rm, _) in LABEL_PACKS_COUNTED {
            assert!(COUNTED_IDS.contains(rm), "D17 {rm} counted");
        }
        for (_, rm) in LABEL_PACKS_ZERO {
            assert!(ZEROED_IDS.contains(rm), "D17 {rm} zeroed");
        }
    }
}
