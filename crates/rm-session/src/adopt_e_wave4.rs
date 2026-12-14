//! Adoption Wave 4, Domain E (Editor/HCI RM-6001..7000):
//! template-fed engine cells zeroed in
//! `docs/mega/fix-e-audit.md`, re-fed real editor state.
//! Counting: `docs/mega/adopt-e-wave4.md`.
//!
//! Subjects are not catalog strings: each workstream's
//! subject is the typed output of its distinct real
//! `COMMAND_REGISTRY` command from Wave 2
//! (`adopt_e_surfaces::SURFACE_CASES`, whose per-workstream
//! checks run here too) dispatched on a shipped example
//! project (scene-graph-showcase / fox-dialogue, or the
//! authored pack-inspect values for E06/E09/E11/E14/E15).
//! The subject is flattened to sorted `path = leaf` entries
//! with volatile identity fields (session id, project paths,
//! sidecar paths, debug id) dropped; every engine below
//! operates on those real entries, so two workstreams never
//! share a subject: command, entries and SHA-256 hash are
//! asserted distinct. The generic subject-state engines
//! (journal, diff/merge3, cache, metrics) are reused from
//! `adopt_c_wave3`, where they were adopted onto render
//! state; here they are fed editor state.
//!
//! - D08/D16/D18/D19/D33/D43/D48: manifest export/import,
//!   observability, journal undo/redo, diff/merge3, cache/
//!   streaming, asset relink, acceptance scenario over the
//!   real subject entries.
//! - D14 is not an in-file model: the subject command is
//!   dispatched under a read-only `Capabilities` grant and
//!   the real dispatch path allows read-class commands and
//!   denies write-class ones with `capability_denied`
//!   (E05/E12/E13/E14; E01 `viewport_state` action=get is
//!   read-scoped in its handler despite the registry's
//!   strongest-scope Write class).
//! - D31: the subject command re-executed on a freshly
//!   seeded manager is digest-equal (deterministic native
//!   session runtime). No real-display/Tauri verdict is
//!   claimed; that stays the user's.
//! - D37/D38: cost and approval gates scaled by the real
//!   subject size and the subject command's real registry
//!   approval class, with distinct authored per-workstream
//!   coefficients/thresholds. No real spend is enforced and
//!   the approval gate is not yet consulted in the live
//!   command path; both limits are stated in the audit doc.
//! - D39: checksummed snapshot written to a real temp file,
//!   restored, corruption refused. D40: revision-checked
//!   store with two real threads contending one revision;
//!   exactly one commit wins.
//! - D20: archived old-format fixtures shipped in the repo
//!   migrated through the shipped `migrate_to_v4`, one
//!   distinct migrated aspect per workstream.
//! - D27: the tutorial in `docs/mega/adopt-e-wave4.md`,
//!   executed step by step in CI.
//! - D35: distinct authored preview/review/final tier plans
//!   per workstream (scales and named losses differ; the
//!   fix-phase single template is asserted gone), applied
//!   to the real subject, plus the shipped `RenderProfile`
//!   tiers applied to each workstream's migrated fixture
//!   project. Editor leg: `editor/src/adoptEWave4.test.tsx`
//!   renders the mounted PerfPanel quality-tier suggestion.
//! - D46: the genuinely legacy `preview_cancel` alias,
//!   deprecated in Wave 3 (`adopt_a_wave3`), executed per
//!   workstream on its editor subject with the warning
//!   asserted and the `job_cancel` replacement proven
//!   equivalent. Limit inherited from Wave 3: the warning
//!   is emitted by that module's entry point, not yet by
//!   raw `SessionManager::dispatch` in `lib.rs`.
//!
//! Honest limits: no frame is rendered, no visual quality,
//! GPU, real-display or screen-reader claim is made.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::adopt_c_wave3::{canonical_entries, sha256_hex, Subject};

/// Dimensions claimed by this wave, each x20 workstreams.
/// D13/D15/D44 (counted in the fix phase) and D17 (counted
/// in Phase G) are deliberately absent: never recounted.
pub const COUNTED_DIMENSIONS: &[u32] = &[
    8, 14, 16, 18, 19, 20, 27, 31, 33, 35, 37, 38, 39, 40, 43, 46, 48,
];

/// RM id for workstream `ws` (1..=20) and dimension `dim`:
/// E01 is RM-6001..6050, E20 is RM-6951..7000.
pub fn rm_id(ws: u8, dim: u32) -> String {
    format!("RM-{}", 6000 + u32::from(ws - 1) * 50 + dim)
}

/// Distinct authored per-workstream plan: quality-tier
/// scales/losses (D35), cost coefficient (D37) and approval
/// threshold in touched entries (D38). Every row differs;
/// the fix-phase D35 failure was one template for all 20.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditorPlan {
    pub workstream: &'static str,
    pub preview_scale: f64,
    pub review_scale: f64,
    pub preview_loss: &'static str,
    pub review_loss: &'static str,
    pub cost_milli_per_entry: u64,
    pub approval_threshold_entries: usize,
}

const fn plan(
    workstream: &'static str,
    preview_scale: f64,
    review_scale: f64,
    preview_loss: &'static str,
    review_loss: &'static str,
    cost_milli_per_entry: u64,
    approval_threshold_entries: usize,
) -> EditorPlan {
    EditorPlan {
        workstream,
        preview_scale,
        review_scale,
        preview_loss,
        review_loss,
        cost_milli_per_entry,
        approval_threshold_entries,
    }
}

pub const PLANS: &[EditorPlan] = &[
    plan(
        "E01",
        0.50,
        0.75,
        "viewport gizmo labels hidden",
        "viewport overlay guides thinned",
        41,
        120,
    ),
    plan(
        "E02",
        1.00,
        1.00,
        "outliner thumbnails deferred",
        "outliner icons monochrome",
        7,
        400,
    ),
    plan(
        "E03",
        1.00,
        1.00,
        "inspector previews deferred",
        "inspector sparklines hidden",
        9,
        300,
    ),
    plan(
        "E04",
        0.75,
        1.00,
        "timeline waveforms summarised",
        "timeline clip labels truncated",
        13,
        250,
    ),
    plan(
        "E05",
        0.75,
        1.00,
        "curve handles simplified",
        "curve tangent readouts hidden",
        17,
        180,
    ),
    plan(
        "E06",
        0.50,
        0.75,
        "material graph previews flat",
        "material graph WGSL view collapsed",
        53,
        90,
    ),
    plan(
        "E07",
        0.50,
        0.75,
        "rig bone labels hidden",
        "rig weight heatmap coarse",
        47,
        110,
    ),
    plan(
        "E08",
        0.75,
        1.00,
        "asset thumbnails low-res",
        "asset hash column hidden",
        11,
        350,
    ),
    plan(
        "E09",
        1.00,
        1.00,
        "script minimap hidden",
        "script inline hints deferred",
        5,
        500,
    ),
    plan(
        "E10",
        1.00,
        1.00,
        "console history windowed",
        "debugger locals truncated",
        6,
        450,
    ),
    plan(
        "E11",
        1.00,
        1.00,
        "palette descriptions hidden",
        "palette recents capped",
        4,
        600,
    ),
    plan(
        "E12",
        1.00,
        1.00,
        "history thumbnails deferred",
        "history diffs summarised",
        8,
        320,
    ),
    plan(
        "E13",
        0.75,
        1.00,
        "autosave copy without assets",
        "recovery preview summarised",
        61,
        60,
    ),
    plan(
        "E14",
        0.75,
        1.00,
        "layout panels stacked",
        "layout dock labels hidden",
        10,
        280,
    ),
    plan(
        "E15",
        1.00,
        1.00,
        "a11y audit sampling reduced",
        "a11y contrast table paged",
        12,
        260,
    ),
    plan(
        "E16",
        1.00,
        1.00,
        "subtitle preview unstyled",
        "subtitle karaoke deferred",
        14,
        240,
    ),
    plan(
        "E17",
        0.75,
        1.00,
        "comment avatars deferred",
        "comment threads collapsed",
        15,
        220,
    ),
    plan(
        "E18",
        0.50,
        0.75,
        "perf graph downsampled",
        "perf percentiles windowed",
        19,
        200,
    ),
    plan(
        "E19",
        0.75,
        1.00,
        "plugin panels sandboxed-lite",
        "plugin icons monochrome",
        23,
        160,
    ),
    plan(
        "E20",
        0.75,
        1.00,
        "telemetry preview aggregated",
        "validation report paged",
        29,
        140,
    ),
];

pub fn plan_for(workstream: &str) -> &'static EditorPlan {
    PLANS
        .iter()
        .find(|p| p.workstream == workstream)
        .expect("plan per workstream")
}

// ---- D08 import/export ----------------------------------------

/// Export a subject as a versioned JSON manifest. Named
/// losses are returned beside it: live editor session state
/// (selection, playhead, undo stack) is not part of the
/// exported subject state and is dropped, stated rather
/// than silent.
pub fn export_manifest(subject: &Subject) -> (String, Vec<String>) {
    let manifest = json!({
        "format": "rustmotion-editor-state",
        "version": 1,
        "workstream": subject.workstream,
        "command": subject.command,
        "project": subject.project,
        "sha256": subject.hash(),
        "entries": subject.entries,
    });
    let losses = vec![
        format!("{} live selection/playhead not exported", subject.command),
        "undo stack and debug sessions not exported".to_string(),
    ];
    (manifest.to_string(), losses)
}

/// Import a manifest produced by [`export_manifest`],
/// verifying format, version and the content hash against
/// the re-canonicalized entries. Tampering is rejected.
pub fn import_manifest(text: &str) -> Result<(String, BTreeMap<String, String>), String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("manifest parse: {e}"))?;
    if value["format"] != "rustmotion-editor-state" {
        return Err(format!("unknown manifest format {}", value["format"]));
    }
    if value["version"] != 1 {
        return Err(format!("unsupported manifest version {}", value["version"]));
    }
    let entries: BTreeMap<String, String> = serde_json::from_value(value["entries"].clone())
        .map_err(|e| format!("manifest entries: {e}"))?;
    let hash = sha256_hex(canonical_entries(&entries).as_bytes());
    if value["sha256"].as_str() != Some(hash.as_str()) {
        return Err("manifest hash mismatch (tampered or stale)".to_string());
    }
    let workstream = value["workstream"]
        .as_str()
        .ok_or("manifest missing workstream")?
        .to_string();
    Ok((workstream, entries))
}

// ---- D35 quality tiers ----------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct TierApplication {
    pub tier: &'static str,
    pub scale: f64,
    pub retained_entries: usize,
    pub loss: &'static str,
}

/// Apply the workstream's authored preview/review/final
/// plan to its real subject: retained entries scale with
/// the tier, the final tier retains everything with no
/// loss, and every non-final loss is named.
pub fn apply_quality_tiers(subject: &Subject) -> Vec<TierApplication> {
    let plan = plan_for(subject.workstream);
    let total = subject.entries.len();
    let retained = |scale: f64| ((total as f64 * scale).ceil() as usize).min(total);
    vec![
        TierApplication {
            tier: "preview",
            scale: plan.preview_scale,
            retained_entries: retained(plan.preview_scale),
            loss: plan.preview_loss,
        },
        TierApplication {
            tier: "review",
            scale: plan.review_scale,
            retained_entries: retained(plan.review_scale),
            loss: plan.review_loss,
        },
        TierApplication {
            tier: "final",
            scale: 1.0,
            retained_entries: total,
            loss: "none",
        },
    ]
}

// ---- D37 cost controls ----------------------------------------

/// Cost in milli-credits of processing the real subject:
/// authored per-entry coefficient for the workstream plus
/// a byte term from the subject's actual canonical size.
pub fn cost_milli_credits(subject: &Subject) -> u64 {
    let plan = plan_for(subject.workstream);
    subject.entries.len() as u64 * plan.cost_milli_per_entry + subject.byte_len() / 16
}

pub fn check_cost_cap(subject: &Subject, cap_milli: u64) -> Result<u64, String> {
    let cost = cost_milli_credits(subject);
    if cost > cap_milli {
        Err(format!(
            "{} cost {cost} milli-credits over cap {cap_milli}",
            subject.workstream
        ))
    } else {
        Ok(cost)
    }
}

// ---- D38 approval gates ---------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    Allow,
    RequireApproval,
}

/// Approval gate scaled by the subject's real entry count
/// against the workstream's authored threshold; the subject
/// command's real registry approval class (destructive /
/// expensive / final_delivery) and an explicitly destructive
/// operation always require approval.
pub fn approval_gate(
    subject: &Subject,
    registry_approval_class: &str,
    touched_entries: usize,
    destructive: bool,
) -> Approval {
    let plan = plan_for(subject.workstream);
    if destructive
        || matches!(
            registry_approval_class,
            "destructive" | "expensive" | "final_delivery"
        )
        || touched_entries > plan.approval_threshold_entries
    {
        Approval::RequireApproval
    } else {
        Approval::Allow
    }
}

// ---- D40 concurrency ------------------------------------------

/// Revision-checked subject store: a writer must name the
/// revision it read; a stale writer is refused, never
/// silently merged over a concurrent commit.
#[derive(Debug, Clone)]
pub struct RevisionStore {
    pub revision: u64,
    pub entries: BTreeMap<String, String>,
}

impl RevisionStore {
    pub fn new(entries: BTreeMap<String, String>) -> RevisionStore {
        RevisionStore {
            revision: 0,
            entries,
        }
    }

    pub fn try_commit(
        &mut self,
        base_revision: u64,
        entries: BTreeMap<String, String>,
    ) -> Result<u64, String> {
        if base_revision != self.revision {
            return Err(format!(
                "stale writer: base revision {base_revision}, store at {}",
                self.revision
            ));
        }
        self.entries = entries;
        self.revision += 1;
        Ok(self.revision)
    }
}

// ---- D20 versioning/migration ---------------------------------

/// One D20 migration case: a real old-format fixture and
/// the distinct migrated aspect asserted for the
/// workstream. `fixture` is a repo-relative project
/// directory, or `template:<id>` for a shipped v3 template
/// first instantiated through real `template_instantiate`
/// dispatch (templates carry `{{variables}}` and only
/// become projects after instantiation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrationCase {
    pub workstream: &'static str,
    pub fixture: &'static str,
    pub aspect: &'static str,
}

const fn mig(
    workstream: &'static str,
    fixture: &'static str,
    aspect: &'static str,
) -> MigrationCase {
    MigrationCase {
        workstream,
        fixture,
        aspect,
    }
}

pub const MIGRATIONS: &[MigrationCase] = &[
    mig(
        "E01",
        "projects/examples/spinning-cube",
        "viewport camera position/fov preserved",
    ),
    mig(
        "E02",
        "tests/fixtures/format-v1",
        "outliner objects preserved, uids assigned",
    ),
    mig(
        "E03",
        "tests/fixtures/format-v3",
        "inspector header name/dims/fps preserved",
    ),
    mig(
        "E04",
        "projects/examples/fox-dialogue",
        "timeline dialogue clips + duration preserved",
    ),
    mig(
        "E05",
        "tests/fixtures/format-v2",
        "curve camera track + tracks preserved",
    ),
    mig(
        "E06",
        "template:product-scene",
        "material background + look profile preserved",
    ),
    mig(
        "E07",
        "projects/examples/character-walk",
        "rig characters + actions preserved",
    ),
    mig(
        "E08",
        "projects/examples/fox-dialogue",
        "asset inventory hashes filled, verify clean",
    ),
    mig(
        "E09",
        "template:explainer-short",
        "script-editable tracks + objects preserved",
    ),
    mig(
        "E10",
        "tests/fixtures/format-v1",
        "debug reparse: migration idempotent, RON round-trips",
    ),
    mig(
        "E11",
        "template:title-sequence",
        "palette-insertable transitions + layers preserved",
    ),
    mig(
        "E12",
        "tests/fixtures/format-v3",
        "history downgrade back to v3 for handoff",
    ),
    mig(
        "E13",
        "projects/examples/fox-dialogue",
        "recovery asset paths stay inside project",
    ),
    mig(
        "E14",
        "template:social-clip",
        "layout portrait width/height preserved",
    ),
    mig(
        "E15",
        "template:dialogue-scene",
        "a11y subtitle style preserved",
    ),
    mig(
        "E16",
        "template:bangla-lesson",
        "localization layers + transitions preserved",
    ),
    mig(
        "E17",
        "projects/examples/fox-dialogue",
        "review audio clips + dialogue preserved",
    ),
    mig(
        "E18",
        "projects/examples/spinning-cube",
        "perf fps/duration schedule preserved",
    ),
    mig(
        "E19",
        "template:product-scene",
        "plugin-visible asset inventory covers references",
    ),
    mig(
        "E20",
        "tests/fixtures/format-v2",
        "testing entity uids observable and unique",
    ),
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use rm_core::{Project, RenderProfile};
    use serde_json::json;

    use super::*;
    use crate::adopt_c_wave3::{
        diff, flatten, merge3, metrics, relink, status_line, stream_chunks, AssetRecord, Journal,
        StateCache,
    };
    use crate::adopt_e_surfaces::{SurfaceCase, SURFACE_CASES};
    use crate::{Capabilities, SessionConfig, SessionManager};

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn manager() -> SessionManager {
        let mut config = SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        SessionManager::new(config).expect("session manager")
    }

    fn dispatch(mgr: &mut SessionManager, command: &str, args: Value) -> Value {
        mgr.dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} failed: [{}] {}", e.code, e.message))
    }

    fn temp_root(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "rm-adopt-e4-{tag}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp root");
        root
    }

    /// Execute one Wave 2 case on a fresh manager and flatten
    /// its typed output to a subject. Volatile identity
    /// fields are dropped so the subject is the editor state,
    /// not the process that produced it. E13's save-as copy
    /// goes to a unique in-workspace path (or the tutorial's
    /// printed path) and is removed afterwards.
    fn execute_case(case: &SurfaceCase, e13_path: Option<&str>) -> Subject {
        let mut mgr = manager();
        if let Some(project) = case.project {
            dispatch(&mut mgr, "project_open", json!({ "path": project }));
        }
        if let Some((setup_command, setup_args)) = case.setup {
            dispatch(&mut mgr, setup_command, setup_args());
        }
        let args = if case.workstream == "E13" {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let path = e13_path.map(str::to_string).unwrap_or_else(|| {
                format!(
                    "target/adopt-e-wave4-autosave-{}-{}",
                    std::process::id(),
                    SEQ.fetch_add(1, Ordering::Relaxed)
                )
            });
            let out = dispatch(
                &mut mgr,
                case.command,
                json!({ "path": path, "copy_assets": true }),
            );
            (case.check)(&out);
            let _ = std::fs::remove_dir_all(repo_root().join(&path));
            return subject_from(case, &out);
        } else {
            (case.args)()
        };
        let out = dispatch(&mut mgr, case.command, args);
        (case.check)(&out);
        subject_from(case, &out)
    }

    fn subject_from(case: &SurfaceCase, out: &Value) -> Subject {
        let (mut entries, mut numeric) = flatten(out);
        let root = repo_root()
            .canonicalize()
            .unwrap_or_else(|_| repo_root())
            .display()
            .to_string();
        let volatile = |key: &str, value: &str| {
            let leaf = key.rsplit(['.', '[']).next().unwrap_or(key);
            matches!(
                leaf,
                "session_id"
                    | "project_dir"
                    | "project_file"
                    | "debug_id"
                    | "sidecar"
                    | "persisted"
                    | "path"
            ) || key.contains("bookmarks")
                || key.contains("snapshots")
                || value.contains(&root)
        };
        entries.retain(|k, v| !volatile(k, v));
        numeric.retain(|k, _| entries.contains_key(k));
        assert!(
            entries.len() >= 3,
            "{} {} subject too thin: {entries:?}",
            case.workstream,
            case.command
        );
        Subject {
            workstream: case.workstream,
            name: case.name,
            command: case.command,
            project: case.project,
            entries,
            numeric,
        }
    }

    /// Collect the 20 real subjects once per test process.
    fn subjects() -> &'static [Subject] {
        static SUBJECTS: std::sync::OnceLock<Vec<Subject>> = std::sync::OnceLock::new();
        SUBJECTS.get_or_init(|| {
            SURFACE_CASES
                .iter()
                .map(|case| execute_case(case, None))
                .collect()
        })
    }

    fn subject(ws: &str) -> &'static Subject {
        subjects()
            .iter()
            .find(|s| s.workstream == ws)
            .expect("subject per workstream")
    }

    #[test]
    fn subjects_are_distinct_real_editor_state() {
        let subjects = subjects();
        assert_eq!(subjects.len(), 20);
        assert_eq!(PLANS.len(), 20);
        let mut commands = BTreeSet::new();
        let mut hashes = BTreeSet::new();
        for subject in subjects {
            assert!(commands.insert(subject.command), "dup {}", subject.command);
            assert!(
                hashes.insert(subject.hash()),
                "dup subject {}",
                subject.workstream
            );
            assert!(
                crate::registry::COMMAND_REGISTRY
                    .iter()
                    .any(|info| info.name == subject.command),
                "{} not registered",
                subject.command
            );
        }
    }

    #[test]
    fn d08_manifest_round_trip_per_workstream() {
        for subject in subjects() {
            let (manifest, losses) = export_manifest(subject);
            assert!(!losses.is_empty(), "{} named losses", subject.workstream);
            let (ws, entries) = import_manifest(&manifest)
                .unwrap_or_else(|e| panic!("{} import: {e}", subject.workstream));
            assert_eq!(ws, subject.workstream);
            assert_eq!(
                entries, subject.entries,
                "{} round-trip",
                subject.workstream
            );
            let tampered = manifest.replacen(
                &subject.entries.values().next().expect("entry").clone(),
                "tampered",
                1,
            );
            if tampered != manifest {
                assert!(
                    import_manifest(&tampered).is_err(),
                    "{} tampered manifest accepted",
                    subject.workstream
                );
            }
            assert!(import_manifest("{}").is_err(), "foreign manifest refused");
        }
    }

    #[test]
    fn d14_read_only_capability_enforced_per_workstream() {
        // Write-class subject commands denied by the real
        // dispatch path; read-class (incl. E01 action=get)
        // succeed with their typed check.
        for case in SURFACE_CASES {
            let mut config = SessionConfig::new(repo_root());
            config.force_fallback_adapter = true;
            config.capabilities = Capabilities::read_only();
            let mut mgr = SessionManager::new(config).expect("manager");
            if let Some(project) = case.project {
                dispatch(&mut mgr, "project_open", json!({ "path": project }));
            }
            let denied = matches!(case.workstream, "E05" | "E12" | "E13" | "E14");
            if !denied {
                if let Some((setup_command, setup_args)) = case.setup {
                    dispatch(&mut mgr, setup_command, setup_args());
                }
            }
            let result = mgr.dispatch(case.command, &(case.args)());
            if denied {
                let err = result.expect_err("write command must be denied read-only");
                assert_eq!(err.code, "capability_denied", "{} D14", case.workstream);
            } else {
                let out = result.unwrap_or_else(|e| {
                    panic!(
                        "{} read command denied: [{}] {}",
                        case.workstream, e.code, e.message
                    )
                });
                (case.check)(&out);
            }
        }
    }

    #[test]
    fn d16_d33_metrics_cache_and_streaming_per_workstream() {
        let mut names = BTreeSet::new();
        for subject in subjects() {
            let metrics = metrics(subject);
            assert!(metrics.len() >= 6, "{} metrics", subject.workstream);
            for (name, value) in &metrics {
                assert!(name.starts_with(subject.command), "{name} namespaced");
                assert!(value.is_finite() && *value >= 0.0, "{name}={value}");
            }
            assert!(names.insert(metrics[0].0.clone()), "metric names distinct");
            let line = status_line(subject, true);
            assert!(line.contains(subject.workstream) && line.contains("ok"));
            assert!(status_line(subject, false).contains("degraded"));

            let mut cache = StateCache::new(1);
            assert!(cache.get(&subject.hash()).is_none(), "cold cache misses");
            cache.put(subject);
            assert_eq!(
                cache.get(&subject.hash()).as_deref(),
                Some(subject.canonical().as_str()),
                "{} cache hit serves real state",
                subject.workstream
            );
            cache.invalidate();
            assert!(
                cache.get(&subject.hash()).is_none(),
                "{} stale version is a miss",
                subject.workstream
            );
            let chunks = stream_chunks(subject, 4);
            assert_eq!(
                chunks.concat(),
                subject.canonical(),
                "{} streamed chunks reassemble byte-identical",
                subject.workstream
            );
        }
    }

    #[test]
    fn d18_d19_journal_diff_and_merge3_per_workstream() {
        for subject in subjects() {
            let original = subject.canonical();
            let mut mutated = subject.entries.clone();
            let key = mutated.keys().next().expect("entry").clone();
            mutated.insert(key.clone(), "\"adopt-e-wave4-edit\"".to_string());
            let edited = canonical_entries(&mutated);
            assert_ne!(edited, original);

            let mut journal = Journal::new(original.clone());
            journal.push(edited.clone());
            assert_eq!(journal.current(), edited);
            assert_eq!(journal.undo(), Some(original.as_str()));
            assert_eq!(journal.redo(), Some(edited.as_str()));
            let restored = Journal::restore(&journal.serialize())
                .unwrap_or_else(|e| panic!("{} restore: {e}", subject.workstream));
            assert_eq!(restored.current(), edited);
            let torn = journal.serialize().replacen('a', "b", 1);
            if torn != journal.serialize() {
                assert!(
                    Journal::restore(&torn).is_err(),
                    "{} torn journal accepted",
                    subject.workstream
                );
            }

            let d = diff(&subject.entries, &mutated);
            assert_eq!(d.changed, vec![key.clone()], "{} diff", subject.workstream);
            // Disjoint edits merge; same-entry edits conflict.
            let mut ours = subject.entries.clone();
            ours.insert(key.clone(), "\"ours\"".to_string());
            let other_key = subject.entries.keys().nth(1).expect("second entry").clone();
            let mut theirs = subject.entries.clone();
            theirs.insert(other_key.clone(), "\"theirs\"".to_string());
            let merged = merge3(&subject.entries, &ours, &theirs).unwrap_or_else(|c| {
                panic!("{} disjoint merge conflicts {c:?}", subject.workstream)
            });
            assert_eq!(merged[&key], "\"ours\"");
            assert_eq!(merged[&other_key], "\"theirs\"");
            let mut conflicting = subject.entries.clone();
            conflicting.insert(key.clone(), "\"conflicting\"".to_string());
            assert!(
                merge3(&subject.entries, &ours, &conflicting).is_err(),
                "{} same-entry conflict must be named",
                subject.workstream
            );
        }
    }

    #[test]
    fn d31_native_runtime_deterministic_per_workstream() {
        for case in SURFACE_CASES {
            let fresh = execute_case(case, None);
            assert_eq!(
                fresh.hash(),
                subject(case.workstream).hash(),
                "{} re-execution on a fresh manager is digest-equal",
                case.workstream
            );
        }
    }

    #[test]
    fn d37_d38_cost_and_approval_gates_per_workstream() {
        for subject in subjects() {
            let cost = cost_milli_credits(subject);
            assert!(cost > 0, "{} cost", subject.workstream);
            assert_eq!(check_cost_cap(subject, cost).expect("at cap"), cost);
            assert!(
                check_cost_cap(subject, cost - 1).is_err(),
                "{} over-cap refused",
                subject.workstream
            );

            let row = crate::registry::COMMAND_REGISTRY
                .iter()
                .find(|info| info.name == subject.command)
                .expect("registered");
            let plan = plan_for(subject.workstream);
            // Small touch: allowed unless the real registry
            // class itself demands approval (E13 destructive).
            let small = approval_gate(subject, row.approval.as_str(), 1, false);
            if row.approval.as_str() == "none" {
                assert_eq!(small, Approval::Allow, "{} small touch", subject.workstream);
            } else {
                assert_eq!(
                    small,
                    Approval::RequireApproval,
                    "{} registry class {} gated",
                    subject.workstream,
                    row.approval.as_str()
                );
            }
            assert_eq!(
                approval_gate(
                    subject,
                    row.approval.as_str(),
                    plan.approval_threshold_entries + 1,
                    false
                ),
                Approval::RequireApproval,
                "{} over-threshold gated",
                subject.workstream
            );
            assert_eq!(
                approval_gate(subject, "none", 1, true),
                Approval::RequireApproval,
                "{} destructive always gated",
                subject.workstream
            );
        }
    }

    #[test]
    fn d39_d40_backup_file_and_concurrent_cas_per_workstream() {
        let root = temp_root("backup");
        for subject in subjects() {
            // D39: snapshot to a real file, restore, corrupt.
            let (manifest, _) = export_manifest(subject);
            let file = root.join(format!("{}-backup.json", subject.workstream));
            std::fs::write(&file, &manifest).expect("write backup");
            let read_back = std::fs::read_to_string(&file).expect("read backup");
            let (ws, entries) = import_manifest(&read_back)
                .unwrap_or_else(|e| panic!("{} restore: {e}", subject.workstream));
            assert_eq!(ws, subject.workstream);
            assert_eq!(
                entries, subject.entries,
                "{} restored state",
                subject.workstream
            );
            let corrupted = read_back.replacen(
                &subject.entries.values().next().expect("entry").clone(),
                "corrupted",
                1,
            );
            if corrupted != read_back {
                std::fs::write(&file, &corrupted).expect("write corrupted backup");
                let corrupted_back = std::fs::read_to_string(&file).expect("read corrupted backup");
                assert!(
                    import_manifest(&corrupted_back).is_err(),
                    "{} corrupted backup accepted",
                    subject.workstream
                );
            }

            // D40: two real threads contend one revision;
            // exactly one commit wins, the stale writer is
            // refused.
            let store = std::sync::Arc::new(std::sync::Mutex::new(RevisionStore::new(
                subject.entries.clone(),
            )));
            let mut handles = Vec::new();
            for tag in ["writer-a", "writer-b"] {
                let store = store.clone();
                let mut entries = subject.entries.clone();
                let key = entries.keys().next().expect("entry").clone();
                entries.insert(key, format!("\"{tag}\""));
                handles.push(std::thread::spawn(move || {
                    store
                        .lock()
                        .expect("store lock")
                        .try_commit(0, entries)
                        .is_ok()
                }));
            }
            let wins: usize = handles
                .into_iter()
                .map(|h| usize::from(h.join().expect("writer thread")))
                .sum();
            assert_eq!(
                wins, 1,
                "{} exactly one concurrent commit wins",
                subject.workstream
            );
            assert_eq!(store.lock().expect("store lock").revision, 1);
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn d43_asset_pipeline_per_workstream() {
        let mut records = Vec::new();
        for subject in subjects() {
            // No-project subjects bind to their nearest
            // shipped example (material/script/palette/layout/
            // a11y state over the fox project).
            let project = subject.project.unwrap_or("projects/examples/fox-dialogue");
            let mut mgr = manager();
            dispatch(&mut mgr, "project_open", json!({ "path": project }));
            let out = dispatch(&mut mgr, "asset_list", json!({}));
            let assets = out["assets"].as_array().expect("assets");
            let asset = assets
                .iter()
                .find(|a| a["exists"] == true && a["sha256"].is_string())
                .unwrap_or_else(|| {
                    panic!(
                        "{} no existing asset in {project}: {out}",
                        subject.workstream
                    )
                });
            let path = asset["path"].as_str().expect("asset path").to_string();
            let bytes = std::fs::read(repo_root().join(project).join(&path))
                .unwrap_or_else(|e| panic!("{} read asset {path}: {e}", subject.workstream));
            assert_eq!(sha256_hex(&bytes), asset["sha256"].as_str().expect("sha"));
            assert_eq!(
                bytes.len() as u64,
                asset["size_bytes"].as_u64().expect("size")
            );
            records.push(AssetRecord {
                workstream: subject.workstream,
                subject_sha256: subject.hash(),
                asset_path: path,
                asset_sha256: asset["sha256"].as_str().expect("sha").to_string(),
                size_bytes: bytes.len() as u64,
            });
        }
        assert_eq!(records.len(), 20);
        for record in &records {
            let found = relink(&records, &record.asset_sha256).expect("relink by hash");
            assert_eq!(found.asset_sha256, record.asset_sha256);
        }
        assert!(
            relink(&records, &"0".repeat(64)).is_none(),
            "unknown hash no relink (name-only impostor refused)"
        );
    }

    #[test]
    fn d48_acceptance_scenario_per_workstream() {
        for subject in subjects() {
            // End-to-end on real state: export -> import ->
            // cache -> journal edit/undo -> metrics, final
            // hash equal to the original subject.
            let (manifest, losses) = export_manifest(subject);
            assert!(!losses.is_empty());
            let (ws, entries) = import_manifest(&manifest).expect("import");
            assert_eq!(ws, subject.workstream);
            assert_eq!(
                sha256_hex(canonical_entries(&entries).as_bytes()),
                subject.hash()
            );
            let mut cache = StateCache::new(1);
            cache.put(subject);
            assert_eq!(
                cache.get(&subject.hash()).as_deref(),
                Some(subject.canonical().as_str())
            );
            let mut mutated = entries.clone();
            let key = mutated.keys().next().expect("entry").clone();
            mutated.insert(key, "\"acceptance-edit\"".to_string());
            let mut journal = Journal::new(canonical_entries(&entries));
            journal.push(canonical_entries(&mutated));
            assert_eq!(journal.undo(), Some(subject.canonical().as_str()));
            assert!(!metrics(subject).is_empty());
            assert!(status_line(subject, true).contains("ok"));
        }
    }

    /// Load one migration fixture (instantiating a shipped
    /// v3 template through real dispatch when asked) and
    /// migrate it through the shipped migration.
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
            let mut config = SessionConfig::new(root.clone());
            config.force_fallback_adapter = true;
            let mut mgr = SessionManager::new(config).expect("manager");
            let outcome = dispatch(
                &mut mgr,
                "template_instantiate",
                json!({ "template_id": template_id, "dest": "scene-out",
                        "variables": { "title": "Adoption Wave 4" } }),
            );
            assert_eq!(
                outcome["template_id"], template_id,
                "{} instantiate",
                case.workstream
            );
            (root.join("scene-out"), Some(root))
        } else {
            (repo_root().join(case.fixture), None)
        };
        let (old, _file) = Project::load(&dir)
            .unwrap_or_else(|e| panic!("{} load {}: {e}", case.workstream, case.fixture));
        assert!(
            old.format_version < 4,
            "{} fixture is genuinely old-format (v{})",
            case.workstream,
            old.format_version
        );
        let migrated = old
            .migrate_to_v4(Some(&dir))
            .unwrap_or_else(|e| panic!("{} migrate: {e}", case.workstream));
        (old, migrated, dir, cleanup)
    }

    #[test]
    fn d20_old_fixtures_migrate_per_workstream() {
        assert_eq!(MIGRATIONS.len(), 20, "D20 covers E01..E20");
        for case in MIGRATIONS {
            let (old, migrated, dir, cleanup) = load_and_migrate(case);
            let label = format!(
                "{} {} ({})",
                case.workstream,
                rm_id(case.workstream[1..].parse().expect("ws number"), 20),
                case.aspect
            );
            assert_eq!(migrated.format_version, 4, "{label}: reaches v4");
            assert_eq!(migrated.scenes.len(), 1, "{label}: one wrapped scene");
            assert_eq!(
                migrated.duration_frames, old.duration_frames,
                "{label}: duration preserved"
            );
            migrated.validate().expect("migrated validates");
            let scene = &migrated.scenes[0];
            assert!(!scene.uid.is_empty(), "{label}: scene uid assigned");
            match case.workstream {
                "E01" => {
                    assert_eq!(scene.camera.position.x, old.camera.position.x, "{label}");
                    assert_eq!(scene.camera.position.z, old.camera.position.z, "{label}");
                    assert_eq!(scene.camera.fov_degrees, old.camera.fov_degrees, "{label}");
                }
                "E02" => {
                    assert_eq!(scene.objects.len(), old.objects.len(), "{label}");
                    assert!(
                        scene.objects.iter().all(|o| !o.uid.is_empty()),
                        "{label}: object uids assigned"
                    );
                }
                "E03" => {
                    assert_eq!(migrated.name, old.name, "{label}: name");
                    assert_eq!(migrated.width, old.width, "{label}: width");
                    assert_eq!(migrated.height, old.height, "{label}: height");
                    assert_eq!(migrated.fps, old.fps, "{label}: fps");
                }
                "E04" => {
                    assert!(!old.dialogue.is_empty(), "{label}: old dialogue present");
                    assert_eq!(scene.dialogue.len(), old.dialogue.len(), "{label}");
                    assert_eq!(scene.duration_frames, old.duration_frames, "{label}");
                }
                "E05" => {
                    assert!(old.camera_track.is_some(), "{label}: old camera track");
                    assert!(scene.camera_track.is_some(), "{label}: camera track kept");
                    assert_eq!(scene.tracks.len(), old.tracks.len(), "{label}: tracks");
                }
                "E06" => {
                    assert_eq!(
                        scene.background.r, old.background.r,
                        "{label}: background r"
                    );
                    assert_eq!(
                        scene.background.g, old.background.g,
                        "{label}: background g"
                    );
                    assert_eq!(
                        scene.background.b, old.background.b,
                        "{label}: background b"
                    );
                    assert_eq!(
                        scene.look.render_profile, old.look.render_profile,
                        "{label}: look profile"
                    );
                }
                "E07" => {
                    assert!(!old.characters.is_empty(), "{label}: old characters");
                    assert_eq!(scene.characters.len(), old.characters.len(), "{label}");
                    assert_eq!(scene.actions.len(), old.actions.len(), "{label}: actions");
                }
                "E08" => {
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
                "E09" => {
                    assert_eq!(scene.tracks.len(), old.tracks.len(), "{label}: tracks");
                    assert_eq!(scene.objects.len(), old.objects.len(), "{label}: objects");
                }
                "E10" => {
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
                "E11" => {
                    assert_eq!(scene.transitions.len(), old.transitions.len(), "{label}");
                    assert_eq!(scene.layers.len(), old.layers.len(), "{label}: layers");
                }
                "E12" => {
                    let down = migrated.downgrade_to_v3().expect("downgrade for handoff");
                    assert_eq!(down.format_version, 3, "{label}: back to v3");
                    assert_eq!(down.dialogue.len(), old.dialogue.len(), "{label}: dialogue");
                    assert_eq!(
                        down.duration_frames, old.duration_frames,
                        "{label}: duration"
                    );
                }
                "E13" => {
                    for asset in &migrated.assets {
                        assert!(
                            !asset.path.starts_with('/') && !asset.path.contains(".."),
                            "{label}: asset path {} stays in project",
                            asset.path
                        );
                    }
                    assert!(
                        migrated.verify_assets(&dir).is_empty(),
                        "{label}: assets clean"
                    );
                }
                "E14" => {
                    assert_eq!(migrated.width, old.width, "{label}: width");
                    assert_eq!(migrated.height, old.height, "{label}: height");
                    assert!(
                        migrated.height > migrated.width,
                        "{label}: portrait layout kept"
                    );
                }
                "E15" => {
                    assert!(old.subtitle_style.is_some(), "{label}: old subtitle style");
                    assert_eq!(
                        migrated.subtitle_style, old.subtitle_style,
                        "{label}: subtitle style preserved"
                    );
                }
                "E16" => {
                    assert_eq!(scene.layers.len(), old.layers.len(), "{label}: layers");
                    assert_eq!(scene.transitions.len(), old.transitions.len(), "{label}");
                    assert_eq!(migrated.name, old.name, "{label}: name");
                }
                "E17" => {
                    assert_eq!(
                        scene.audio_clips.len(),
                        old.audio_clips.len(),
                        "{label}: audio"
                    );
                    assert_eq!(
                        scene.dialogue.len(),
                        old.dialogue.len(),
                        "{label}: dialogue"
                    );
                }
                "E18" => {
                    assert_eq!(migrated.fps, old.fps, "{label}: fps");
                    assert_eq!(
                        migrated.computed_duration_frames(),
                        old.duration_frames,
                        "{label}: computed schedule preserved"
                    );
                }
                "E19" => {
                    assert_eq!(
                        migrated.assets.len(),
                        migrated.referenced_asset_paths().len(),
                        "{label}: inventory covers references"
                    );
                }
                "E20" => {
                    let uids = migrated.all_uids();
                    assert!(!uids.is_empty(), "{label}: uids observable");
                    let mut sorted = uids.clone();
                    sorted.sort_unstable();
                    sorted.dedup();
                    assert_eq!(sorted.len(), uids.len(), "{label}: uids unique");
                }
                other => panic!("unexpected D20 workstream {other}"),
            }
            if let Some(root) = cleanup {
                let _ = std::fs::remove_dir_all(&root);
            }
        }
    }

    #[test]
    fn d27_tutorial_steps_execute_and_match_the_doc() {
        let doc = std::fs::read_to_string(repo_root().join("docs/mega/adopt-e-wave4.md"))
            .expect("tutorial doc exists");
        for case in SURFACE_CASES {
            let title = format!("Tutorial {}:", case.workstream);
            assert!(
                doc.contains(&title),
                "{} tutorial title in doc",
                case.workstream
            );
            assert!(
                doc.contains(case.command),
                "{} tutorial step {} printed in doc",
                case.workstream,
                case.command
            );
            if let Some(project) = case.project {
                assert!(
                    doc.contains(project),
                    "{} tutorial project {project} printed in doc",
                    case.workstream
                );
            }
            // Execute exactly the printed steps: open the
            // project, run any setup, run the command, check
            // the typed result. E13 uses the printed path.
            let fresh = if case.workstream == "E13" {
                assert!(
                    doc.contains("target/adopt-e-wave4-tutorial-autosave"),
                    "E13 tutorial path printed in doc"
                );
                execute_case(case, Some("target/adopt-e-wave4-tutorial-autosave"))
            } else {
                execute_case(case, None)
            };
            assert_eq!(
                fresh.hash(),
                subject(case.workstream).hash(),
                "{} tutorial outcome matches the subject",
                case.workstream
            );
        }
    }

    #[test]
    fn d35_quality_tiers_distinct_and_applied_per_workstream() {
        // The fix-phase failure was one template shape for
        // all 20; authored plans must all differ.
        let shapes: BTreeSet<String> = PLANS
            .iter()
            .map(|p| {
                format!(
                    "{}|{}|{}|{}",
                    p.preview_scale, p.review_scale, p.preview_loss, p.review_loss
                )
            })
            .collect();
        assert_eq!(shapes.len(), 20, "D35 plans are distinct, not one template");
        let losses: BTreeSet<&str> = PLANS.iter().map(|p| p.preview_loss).collect();
        assert_eq!(losses.len(), 20, "D35 preview losses distinct");

        let tiers = [
            (RenderProfile::Preview, 0.5f32, 512u32, 1u32, false),
            (RenderProfile::Standard, 1.0, 1024, 1, true),
            (RenderProfile::Film, 1.0, 2048, 4, true),
        ];
        for case in MIGRATIONS {
            let subject = subject(case.workstream);
            let applied = apply_quality_tiers(subject);
            assert_eq!(applied.len(), 3);
            assert!(
                applied[0].scale <= applied[1].scale,
                "{} monotonic",
                case.workstream
            );
            assert!(
                applied[1].scale <= applied[2].scale,
                "{} monotonic",
                case.workstream
            );
            assert_eq!(applied[2].retained_entries, subject.entries.len());
            assert_eq!(
                applied[2].loss, "none",
                "{} final tier lossless",
                case.workstream
            );
            assert_ne!(
                applied[0].loss, "none",
                "{} preview loss named",
                case.workstream
            );
            assert!(
                applied[0].retained_entries <= applied[2].retained_entries,
                "{} preview retains no more than final",
                case.workstream
            );

            // Shipped RenderProfile tiers applied to the
            // workstream's real migrated fixture project.
            let (_old, migrated, _dir, cleanup) = load_and_migrate(case);
            for (profile, scale, shadow, msaa, post) in tiers {
                assert_eq!(profile.resolution_scale(), scale);
                assert_eq!(profile.shadow_map_size(), shadow);
                assert_eq!(profile.msaa_samples(), msaa);
                assert_eq!(profile.post_enabled(), post);
                let mut tiered = migrated.clone();
                tiered.look.render_profile = profile;
                for scene in &mut tiered.scenes {
                    scene.look.render_profile = profile;
                }
                tiered.validate().expect("tier-applied project validates");
                let text = tiered.to_ron().expect("serialize tier-applied");
                let reparsed = Project::from_ron(&text).expect("reparse tier-applied");
                assert_eq!(
                    reparsed.look.render_profile, profile,
                    "{} tier {profile:?} persisted",
                    case.workstream
                );
            }
            assert!(
                RenderProfile::parse("ultra").is_err(),
                "{} unknown tier refused, never clamped",
                case.workstream
            );
            if let Some(root) = cleanup {
                let _ = std::fs::remove_dir_all(&root);
            }
        }
    }

    #[test]
    fn d46_preview_cancel_alias_deprecated_per_workstream() {
        let mut mgr = manager();
        // The deprecated name is genuinely shipped: the live
        // registry lists it as an alias of the replacement.
        let registry = dispatch(&mut mgr, "command_registry", json!({}));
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
        assert_eq!(
            crate::adopt_a_wave3::deprecation_warning("job_cancel"),
            None
        );

        for subject in subjects() {
            // Distinct subject per workstream: its real
            // editor state, bound into the preview job id.
            let job_id = format!(
                "{}-{}-preview-{}",
                subject.workstream,
                subject.command,
                &subject.hash()[..8]
            );
            let (warning, result) = crate::adopt_a_wave3::dispatch_deprecated(
                &mut mgr,
                "preview_cancel",
                &json!({ "job_id": job_id }),
            );
            let warning = warning
                .unwrap_or_else(|| panic!("{} deprecation warning emitted", subject.workstream));
            assert!(
                warning.contains("preview_cancel")
                    && warning.contains("job_cancel")
                    && warning.contains("0.3.0"),
                "{} warning names replacement + window: {warning}",
                subject.workstream
            );
            let err = result.expect_err("unknown preview job is not_found");
            assert_eq!(err.code, "not_found", "{} alias routed", subject.workstream);

            let (warning, result) = crate::adopt_a_wave3::dispatch_deprecated(
                &mut mgr,
                "job_cancel",
                &json!({ "job_id": job_id }),
            );
            assert_eq!(warning, None, "{} replacement unwarned", subject.workstream);
            let err = result.expect_err("unknown job is not_found");
            assert_eq!(
                err.code, "not_found",
                "{} replacement routed",
                subject.workstream
            );
        }
    }

    #[test]
    fn counted_ids_partition_against_fix_e_zeroed_pool() {
        // In scope: 17 dimensions x E01..E20 = 340 cells,
        // all from the fix-e zeroed pool (template-fed
        // engines + D20/D27/D35/D46). Dimensions counted in
        // the fix phase (D13/D15/D44), Phase G (D17) or
        // Wave 2 (D04/D05/D07/D28/D29/D41/D45) are absent,
        // so nothing is recounted.
        let mut ids = BTreeSet::new();
        for dim in COUNTED_DIMENSIONS {
            assert!(
                !matches!(*dim, 4 | 5 | 7 | 13 | 15 | 17 | 28 | 29 | 41 | 44 | 45),
                "D{dim:02} already counted in an earlier phase"
            );
            for ws in 1..=20u8 {
                let id = rm_id(ws, *dim);
                let number: u32 = id[3..].parse().expect("rm number");
                assert!((6001..=7000).contains(&number), "{id} in Domain E range");
                assert!(ids.insert(id), "duplicate counted id");
            }
        }
        assert_eq!(ids.len(), 340, "17 dimensions x 20 workstreams");
        assert_eq!(rm_id(1, 8), "RM-6008");
        assert_eq!(rm_id(20, 48), "RM-6998");
    }
}
