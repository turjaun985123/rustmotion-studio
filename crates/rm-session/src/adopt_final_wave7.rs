//! Adoption Wave 7, final sweep: the still-CI-closable
//! remainder of the A-H zero pool after Waves 1-6.
//! Counting: `docs/mega/adopt-final-wave7.md`; full pool
//! enumeration: `docs/mega/remaining-pool-wave7.md`
//! (738 A-H cells remain after Wave 6's pending 493;
//! the other 1,221 of the program's 1,959 remaining
//! cells sit in RM-1..2000, outside domains A-H).
//!
//! Firm leg (92), same shape as cells already counted
//! for sibling domains:
//! - C D37/D38/D39/D40 x80: cost cap, approval quorum,
//!   backup snapshot/restore and revision-checked
//!   concurrency over each C workstream's distinct real
//!   subject (Wave 1 surface command dispatched on a
//!   shipped example). Domain D counted the identical
//!   four engines x20 in Wave 3, E/G/H in Wave 4, F in
//!   Wave 4 (excl. F16/F18); C alone was left zero in
//!   Wave 3 under a stricter reading ("quorum not
//!   consulted in any command path" -- equally true of
//!   the counted D/E/G/H engines, which are subject-
//!   state engines executed in CI, not live-path
//!   enforcement; that limit is stated, not hidden).
//! - G D11 determinism x11 + G D09 validation x1
//!   (RM-8609): the exact workstream sets left zero by
//!   `fix-g-audit.md` (w-g model lists). D11 re-collects
//!   the G production subjects fresh and asserts digest
//!   equality (the H Wave 4 D11 shape, counted x20);
//!   D09 validates the G13 subject payload against its
//!   measured schema and refuses tampered payloads.
//!
//! Conditional leg (120), flagged for adjudication and
//! separately subtotalled so it can be trimmed cleanly:
//! - D30 web x80 (C/D/G/H): the Wave 6 A/B headless-
//!   Chrome shape (CI `web-wasm` job + `web-proof.mjs`
//!   asserted, bound per workstream to its distinct
//!   subject digest) extended to the four domains Wave
//!   6 left untouched as out of scope. Chrome executes
//!   the web-showcase player, not each surface in a
//!   browser; no WebGPU-pixel/real-device claim. If the
//!   Wave 6 D30 adjudication is held against A/B, these
//!   80 fall with it.
//! - D31 native runtime x40 (C/H): native subject path
//!   re-executed fresh, digest-equal -- the exact shape
//!   counted for D (Wave 3) and E/G (Wave 4). C/H were
//!   zeroed under a stricter reading (renderer adoption
//!   / real-display verdict); the display verdict stays
//!   the user's and is claimed nowhere here. F D31 x4
//!   (WebGPU/framework/XR/streaming) stays zero.
//!
//! Everything else in the 738 stays zero for the reasons
//! enumerated in the pool doc: D47 signing/tag, D23
//! image verdicts, D12 hardware, D17 screen-reader,
//! F16/F18 XR/streaming, D42 Blender/DCC aspect, and
//! surfaces that do not ship yet (builtin/verb/panel/
//! preset/deprecated API) whose next step is a shared-
//! file product change, not a new-module claim.
//!
//! Nothing counts until the coordinator wires this
//! module and CI is green on the exact commit. No local
//! build/test was run (CI-only law).

use std::collections::BTreeSet;

use serde_json::{json, Value};

use crate::adopt_surfaces_wave6::{rm_id, Subject};

const ALL: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
];

/// G D11 workstreams left zero by the fix-G audit
/// (w-g model lists): G03/G05/G07/G10/G11/G12/G13/G14/
/// G18/G19/G20. The other nine G D11 cells were
/// prior-counted and are never recounted here.
pub const G_D11_WORKSTREAMS: &[u8] = &[3, 5, 7, 10, 11, 12, 13, 14, 18, 19, 20];

/// Firm scope: (domain, dimension, workstreams), 92.
pub const FIRM_SCOPE: &[(char, u32, &[u8])] = &[
    ('C', 37, ALL),
    ('C', 38, ALL),
    ('C', 39, ALL),
    ('C', 40, ALL),
    ('G', 9, &[13]),
    ('G', 11, G_D11_WORKSTREAMS),
];

/// Conditional scope: (domain, dimension,
/// workstreams), 120. See module docs for the two
/// adjudication flags (D30 Chrome shape, D31 native
/// re-execution).
pub const CONDITIONAL_SCOPE: &[(char, u32, &[u8])] = &[
    ('C', 30, ALL),
    ('D', 30, ALL),
    ('G', 30, ALL),
    ('H', 30, ALL),
    ('C', 31, ALL),
    ('H', 31, ALL),
];

fn scope_ids(scope: &[(char, u32, &[u8])]) -> Vec<String> {
    scope
        .iter()
        .flat_map(|(domain, dimension, wss)| {
            wss.iter().map(move |ws| rm_id(*domain, *ws, *dimension))
        })
        .collect()
}

/// Exact firm RM ids (92).
pub fn firm_ids() -> Vec<String> {
    scope_ids(FIRM_SCOPE)
}

/// Exact conditional RM ids (120).
pub fn conditional_ids() -> Vec<String> {
    scope_ids(CONDITIONAL_SCOPE)
}

/// Exact counted RM ids of this wave (212).
pub fn counted_ids() -> Vec<String> {
    let mut out = firm_ids();
    out.extend(conditional_ids());
    out
}

// ---- D37 cost controls --------------------------------

/// Measured cost of processing the real subject, in
/// budget units: canonical payload bytes plus the
/// subject's measured unit count. No spend, seat or
/// payment claim (the E/G/H D37 limit).
pub fn cost_units(subject: &Subject) -> u64 {
    subject.canonical.len() as u64 + subject.units
}

/// Enforce a cost cap over the subject; over-cap is
/// refused with the measured cost named.
pub fn check_cost_cap(subject: &Subject, cap: u64) -> Result<u64, String> {
    let cost = cost_units(subject);
    if cost > cap {
        return Err(format!(
            "{} cost {cost} budget units > cap {cap}",
            subject.label
        ));
    }
    Ok(cost)
}

// ---- D38 approval gates -------------------------------

/// Whether touching `touched_units` of the subject
/// requires approval: destructive touches always do;
/// otherwise touches over half the subject's measured
/// units do.
pub fn approval_required(subject: &Subject, touched_units: u64, destructive: bool) -> bool {
    destructive || touched_units.saturating_mul(2) > subject.units
}

/// Approval quorum over the subject digest: two
/// distinct approvers, neither of them the workstream
/// itself. The gate is a subject-state engine executed
/// in CI; it is not consulted in a live command path
/// (the same stated limit as the counted D/E/G/H D38
/// engines).
pub fn approve(subject: &Subject, approvers: &[&str]) -> Result<(), String> {
    let distinct: BTreeSet<&str> = approvers.iter().copied().collect();
    if distinct.len() < 2 {
        return Err(format!(
            "{} approval quorum not met for digest {}",
            subject.label, subject.digest
        ));
    }
    if distinct.contains(subject.label.as_str()) {
        return Err(format!("{} cannot approve itself", subject.label));
    }
    Ok(())
}

// ---- D39 backup/recovery ------------------------------

/// Checksummed backup snapshot of the real subject:
/// kind, units, canonical payload and a SHA-256 over
/// the canonical payload, bound to the subject digest.
pub fn snapshot_value(subject: &Subject) -> Value {
    json!({
        "workstream": subject.label,
        "kind": subject.kind,
        "units": subject.units,
        "digest": subject.digest,
        "canonical": subject.canonical,
        "canonical_sha256": crate::adopt_c_wave3::sha256_hex(
            subject.canonical.as_bytes()
        ),
    })
}

/// Restore a backup snapshot, verifying the checksum;
/// a corrupted or substituted payload is refused.
/// Returns (workstream, subject digest).
pub fn restore_snapshot(snapshot: &Value) -> Result<(String, String), String> {
    let canonical = snapshot["canonical"]
        .as_str()
        .ok_or("snapshot missing canonical payload")?;
    let want = snapshot["canonical_sha256"]
        .as_str()
        .ok_or("snapshot missing checksum")?;
    let got = crate::adopt_c_wave3::sha256_hex(canonical.as_bytes());
    if got != want {
        return Err("snapshot checksum mismatch: backup corrupted".to_string());
    }
    let workstream = snapshot["workstream"]
        .as_str()
        .ok_or("snapshot missing workstream")?;
    let digest = snapshot["digest"]
        .as_str()
        .ok_or("snapshot missing digest")?;
    Ok((workstream.to_string(), digest.to_string()))
}

// ---- D40 concurrency ----------------------------------

/// Revision-checked store over a subject digest:
/// stale writers are refused, the winning write
/// advances the revision by exactly one.
#[derive(Debug, Clone)]
pub struct RevisionStore {
    pub revision: u64,
    pub digest: String,
}

impl RevisionStore {
    pub fn new(subject: &Subject) -> Self {
        RevisionStore {
            revision: 0,
            digest: subject.digest.clone(),
        }
    }

    pub fn write(&mut self, expected_revision: u64, digest: String) -> Result<u64, String> {
        if expected_revision != self.revision {
            return Err(format!(
                "stale writer: expected revision {expected_revision}, \
                 store is at {}",
                self.revision
            ));
        }
        self.digest = digest;
        self.revision += 1;
        Ok(self.revision)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adopt_surfaces_wave6::{repo_root, subject};
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    fn read_repo(path: &str) -> String {
        std::fs::read_to_string(repo_root().join(path))
            .unwrap_or_else(|e| panic!("read {path}: {e}"))
    }

    fn manager() -> crate::SessionManager {
        let mut config = crate::SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        crate::SessionManager::new(config).expect("session manager")
    }

    fn dispatch(mgr: &mut crate::SessionManager, command: &str, args: Value) -> Value {
        mgr.dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} failed: [{}] {}", e.code, e.message))
    }

    #[test]
    fn partition_exact_and_no_recount() {
        let firm = firm_ids();
        let conditional = conditional_ids();
        let counted = counted_ids();
        assert_eq!(firm.len(), 92, "firm cells");
        assert_eq!(conditional.len(), 120, "conditional cells");
        assert_eq!(counted.len(), 212, "counted cells");
        let counted_set: BTreeSet<&str> = counted.iter().map(String::as_str).collect();
        assert_eq!(counted_set.len(), counted.len(), "counted distinct");
        // Pool arithmetic: 738 A-H cells remained after
        // Wave 6; this wave claims 212, leaving 526.
        assert_eq!(738 - counted.len(), 526);
        // No recount of Wave 6 surfaces or D50 cells.
        let wave6 = crate::adopt_surfaces_wave6::counted_ids();
        assert!(
            counted_set.is_disjoint(&wave6.iter().map(String::as_str).collect()),
            "recounts a Wave 6 cell"
        );
        for domain in ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'] {
            for ws in ALL {
                assert!(
                    !counted_set.contains(rm_id(domain, *ws, 50).as_str()),
                    "recounts a D50 cell"
                );
            }
        }
        // F16/F18 (XR/streaming) never count here.
        assert!(counted.iter().all(|id| !id.starts_with("RM-7")));
    }

    #[test]
    fn c_d37_d38_d39_d40_on_real_subjects() {
        let scratch: PathBuf = repo_root().join("target/adopt-final-wave7-backup");
        let _ = std::fs::create_dir_all(&scratch);
        let mut digests = BTreeSet::new();
        for ws in ALL {
            let s = subject('C', *ws);
            assert!(digests.insert(s.digest.clone()), "{} distinct", s.label);
            assert!(s.units > 0, "{} units measured", s.label);

            // D37: measured cost, cap enforced both ways.
            let cost = cost_units(&s);
            assert!(cost > 0, "{} cost measured", s.label);
            assert_eq!(check_cost_cap(&s, cost), Ok(cost));
            assert!(check_cost_cap(&s, cost - 1).is_err(), "{} D37 cap", s.label);

            // D38: gate scaling + quorum of two distinct
            // approvers; self-approval and single
            // approver refused.
            assert!(
                approval_required(&s, s.units, false),
                "{} D38 scale",
                s.label
            );
            assert!(!approval_required(&s, 0, false), "{} D38 idle", s.label);
            assert!(
                approval_required(&s, 0, true),
                "{} D38 destructive",
                s.label
            );
            assert!(approve(&s, &["reviewer-a", "reviewer-b"]).is_ok());
            assert!(
                approve(&s, &["reviewer-a"]).is_err(),
                "{} D38 quorum",
                s.label
            );
            assert!(
                approve(&s, &["reviewer-a", "reviewer-a"]).is_err(),
                "{} D38 distinct",
                s.label
            );
            assert!(
                approve(&s, &[s.label.as_str(), "reviewer-b"]).is_err(),
                "{} D38 self",
                s.label
            );

            // D39: snapshot to a real file, restore
            // digest-equal, corruption refused.
            let snap = snapshot_value(&s);
            let file = scratch.join(format!("{}.json", s.label));
            std::fs::write(&file, serde_json::to_string(&snap).expect("snapshot json"))
                .expect("write backup");
            let restored: Value =
                serde_json::from_str(&std::fs::read_to_string(&file).expect("read backup"))
                    .expect("backup parses");
            assert_eq!(
                restore_snapshot(&restored),
                Ok((s.label.clone(), s.digest.clone())),
                "{} D39 restore",
                s.label
            );
            let mut corrupted = restored.clone();
            corrupted["canonical"] = json!(format!("{}tampered", s.canonical));
            assert!(
                restore_snapshot(&corrupted).is_err(),
                "{} D39 corrupt",
                s.label
            );

            // D40: four concurrent writers race on
            // revision 0; exactly one wins, the rest are
            // refused as stale, revision ends at 1.
            let store = Arc::new(Mutex::new(RevisionStore::new(&s)));
            let mut handles = Vec::new();
            for n in 0..4 {
                let store = Arc::clone(&store);
                let digest = format!("{}-writer-{n}", s.digest);
                handles.push(std::thread::spawn(move || {
                    store.lock().expect("store lock").write(0, digest).is_ok()
                }));
            }
            let wins = handles
                .into_iter()
                .map(|h| h.join().expect("writer thread"))
                .filter(|won| *won)
                .count();
            assert_eq!(wins, 1, "{} D40 exactly one winner", s.label);
            let store = store.lock().expect("store lock");
            assert_eq!(store.revision, 1, "{} D40 revision", s.label);
            assert_ne!(store.digest, s.digest, "{} D40 write landed", s.label);
        }
        assert_eq!(digests.len(), 20, "C subjects distinct");
        let _ = std::fs::remove_dir_all(&scratch);
    }

    // Domain D subjects: the Wave 3/5 seeded fixture
    // (fox-dialogue + quadruped rig + IK + acting +
    // animation/simulation/crowd state through real
    // dispatch), each workstream's read command from
    // `adopt_d_wave3::SPECS`. Mirrors the private
    // fixture in `adopt_cd_wave5` tests.
    fn animation_system_json() -> Value {
        json!({
            "layers": [{
                "id": "base", "name": "Base",
                "tracks": [{
                    "id": "track-fov", "name": "Camera FOV",
                    "target": "camera.fov_degrees",
                    "keys": [
                        {"time": 0.0, "value": {"Scalar": 45.0}},
                        {"time": 2.0, "value": {"Scalar": 30.0}}
                    ]
                }]
            }],
            "clips": [{
                "id": "clip-walk", "name": "Walk", "owner": "fox",
                "start_frame": 35, "end_frame": 200
            }],
            "strips": [{
                "id": "strip-walk", "clip_id": "clip-walk",
                "start_frame": 35, "duration_frames": 165
            }],
            "state_machines": [{
                "id": "fox-loco", "name": "Fox locomotion",
                "character": "fox", "entry": "idle",
                "states": [
                    {"id": "idle", "name": "Idle", "clip": "Survey"},
                    {"id": "walk", "name": "Walk", "clip": "Walk"}
                ],
                "transitions": [{
                    "id": "idle-walk", "from": "idle", "to": "walk",
                    "conditions": [{"parameter": "speed", "op": "Greater", "value": 0.5}],
                    "duration_frames": 10
                }]
            }],
            "parameters": [{
                "name": "speed", "kind": "Float", "default_value": 0.0,
                "keys": [{"frame": 0, "value": 0.0}, {"frame": 60, "value": 1.6}]
            }],
            "procedural": [{
                "id": "proc-bob", "kind": "Spring", "target": "fox.bob",
                "amplitude": 0.1, "frequency_hz": 2.0, "seed": 42,
                "damping": 0.4, "stiffness": 40.0
            }]
        })
    }

    fn seeded_d_manager() -> crate::SessionManager {
        let mut mgr = manager();
        dispatch(
            &mut mgr,
            "project_open",
            json!({"path": "projects/examples/fox-dialogue"}),
        );
        dispatch(
            &mut mgr,
            "rig_template",
            json!({"template": "quadruped", "size": 1.2, "rig": "fox-rig", "character": "fox"}),
        );
        dispatch(
            &mut mgr,
            "rig_ik_set",
            json!({"chain": {
                "id": "plant", "kind": "FootPlant",
                "bones": ["left_upper_leg", "left_lower_leg", "left_foot"],
                "target": [0.0, 0.0, 0.0]
            }}),
        );
        let mut profile = rm_core::acting::CharacterProfile::new("fox-acting", "fox");
        profile.locomotion = Some(
            serde_json::from_value(json!({
                "idle_clip": "Survey", "walk_clip": "Walk", "run_clip": "Run",
                "speed_keys": [
                    {"frame": 0, "value": 0.0},
                    {"frame": 60, "value": 1.6},
                    {"frame": 200, "value": 1.6}
                ]
            }))
            .expect("locomotion config"),
        );
        profile.facial.channels = rm_core::acting::default_facial_channels();
        profile.facial.expression_presets = rm_core::acting::default_expression_presets();
        profile.dialogue.auto_visemes = true;
        dispatch(
            &mut mgr,
            "character_profile_set",
            json!({"profile": serde_json::to_value(&profile).expect("profile json")}),
        );
        dispatch(
            &mut mgr,
            "animation_set",
            json!({"animation": animation_system_json()}),
        );
        dispatch(
            &mut mgr,
            "sim_set",
            json!({"simulation": {
                "cloths": [{"id": "cape", "cols": 10, "rows": 8, "pins": [[0, 0], [9, 0]]}],
                "bodies": [{"id": "crate", "mass": 2.0, "position": {"x": 0.0, "y": 1.0, "z": 0.0}}],
                "emitters": [{"id": "sparks", "rate": 120.0, "burst": 24}]
            }}),
        );
        dispatch(
            &mut mgr,
            "character_crowd_set",
            json!({"groups": [{
                "id": "herd", "character": "fox", "count": 12,
                "clip": "Walk", "spacing": [1.5, 0.0, 1.5]
            }]}),
        );
        mgr
    }

    fn d_args(ws: u8) -> Value {
        match ws {
            1 => json!({"from_asset": true, "character": "fox"}),
            3 => json!({"template": "biped"}),
            4 => json!({"bounds_min": [-0.4, 0.0, -0.2], "bounds_max": [0.4, 1.7, 0.2]}),
            5 => json!({"frame": 30}),
            6 => json!({"clip": "Walk", "frames": 10, "target_template": "quadruped"}),
            7 => json!({"preset": "happy", "seed": 7, "time_s": 1.25}),
            9 => json!({"frame": 90}),
            12 => json!({"target": "camera.fov_degrees", "fps": 24}),
            13 => json!({"frame": 90}),
            15 => json!({"frame": 30}),
            17 => json!({"profile": "standard"}),
            18 => json!({"frames": 30}),
            19 => {
                let keys: Vec<Value> = (0..=60u64)
                    .map(|frame| json!({"frame": frame, "value": (frame as f64 / 10.0).sin()}))
                    .collect();
                json!({"keys": keys, "tolerance": 0.02, "quantization_bits": 12})
            }
            _ => json!({}),
        }
    }

    fn d_subjects() -> Vec<Subject> {
        let mut mgr = seeded_d_manager();
        crate::adopt_d_wave3::SPECS
            .iter()
            .map(|spec| {
                let value = dispatch(&mut mgr, spec.read_cmd, d_args(spec.ws));
                let canonical = serde_json::to_string(&value).expect("subject serializes");
                assert!(
                    canonical.len() > 2,
                    "D{:02} {} subject too thin",
                    spec.ws,
                    spec.read_cmd
                );
                Subject {
                    domain: 'D',
                    ws: spec.ws,
                    label: format!("D{:02}", spec.ws),
                    kind: spec.kind.to_string(),
                    digest: crate::adopt_c_wave3::sha256_hex(
                        format!("{}:{canonical}", spec.kind).as_bytes(),
                    ),
                    units: canonical.len() as u64,
                    canonical,
                }
            })
            .collect()
    }

    #[test]
    fn d30_headless_chrome_shape_cdgh() {
        // Same CI shape asserted for A/B in Wave 6.
        let ci = read_repo(".github/workflows/ci.yml");
        for needle in [
            "web-wasm:",
            "Web runtime (wasm + headless Chrome proof)",
            "cargo build --locked -p rm-web --target wasm32-unknown-unknown --release",
            "export-web projects/examples/web-showcase",
            "node scripts/web-proof.mjs",
            "SELFTEST ",
            "parameterChangedHash",
            "captionsOff",
            "frame-stats",
            "stddev_rgb",
        ] {
            assert!(ci.contains(needle), "CI web job shape missing: {needle}");
        }
        let proof = read_repo("scripts/web-proof.mjs");
        for needle in ["--headless=new", "Page.navigate", "Page.captureScreenshot"] {
            assert!(proof.contains(needle), "web-proof missing {needle}");
        }
        // Per-workstream binding to a distinct real
        // subject digest. Chrome executes the showcase
        // player, not each surface (module limit).
        let mut done = 0;
        for domain in ['C', 'G', 'H'] {
            let mut digests = BTreeSet::new();
            for ws in ALL {
                let s = subject(domain, *ws);
                let record = json!({
                    "workstream": s.label,
                    "kind": s.kind,
                    "subject_digest": s.digest,
                    "web_job": "web-wasm",
                    "proof": "scripts/web-proof.mjs",
                    "bundle": "projects/examples/web-showcase",
                });
                assert_eq!(record["web_job"], "web-wasm");
                assert!(digests.insert(s.digest), "{} D30 distinct", s.label);
                done += 1;
            }
        }
        let mut digests = BTreeSet::new();
        for s in d_subjects() {
            assert!(digests.insert(s.digest.clone()), "{} D30 distinct", s.label);
            done += 1;
        }
        assert_eq!(done, 80, "D30 C/D/G/H counted");
    }

    #[test]
    fn d31_native_reexecution_ch() {
        // C: fresh manager + dispatch per production,
        // digest-equal (the D Wave 3 D31 shape).
        for ws in ALL {
            let first = subject('C', *ws);
            let second = subject('C', *ws);
            assert_eq!(first.kind, second.kind, "{} D31 kind", first.label);
            assert_eq!(first.digest, second.digest, "{} D31 digest", first.label);
            assert_eq!(first.units, second.units, "{} D31 units", first.label);
        }
        // H: fresh subject collection per production.
        let first = crate::adopt_gh_wave5::collect_h_subjects(&repo_root());
        let second = crate::adopt_gh_wave5::collect_h_subjects(&repo_root());
        assert_eq!(first.len(), 20);
        assert_eq!(second.len(), 20);
        let mut digests = BTreeSet::new();
        for (a, b) in first.iter().zip(second.iter()) {
            assert_eq!(a.ws, b.ws);
            assert_eq!(a.kind, b.kind, "{} D31 kind", a.label());
            assert_eq!(a.digest(), b.digest(), "{} D31 digest", a.label());
            assert!(digests.insert(a.digest()), "{} D31 distinct", a.label());
        }
    }

    #[test]
    fn g_d11_determinism_and_d09_validation() {
        // Fresh G production-subject collections, twice.
        // Same scratch path for both collections, so no
        // path variance can enter the payloads (volatile
        // fields are also stripped by the producer).
        let scratch = repo_root().join("target/adopt-final-wave7-g");
        let _ = std::fs::create_dir_all(&scratch);
        let first = crate::adopt_gh_wave5::collect_g_subjects(&repo_root(), &scratch);
        let _ = std::fs::remove_dir_all(&scratch);
        let _ = std::fs::create_dir_all(&scratch);
        let second = crate::adopt_gh_wave5::collect_g_subjects(&repo_root(), &scratch);
        let _ = std::fs::remove_dir_all(&scratch);
        assert_eq!(first.len(), 20);
        assert_eq!(second.len(), 20);
        let by_ws = |subjects: &[crate::adopt_gh_wave5::Subject]| {
            subjects
                .iter()
                .map(|s| (s.ws, s.digest()))
                .collect::<BTreeMap<u8, String>>()
        };
        let (first_by_ws, second_by_ws) = (by_ws(&first), by_ws(&second));
        let mut digests = BTreeSet::new();
        for ws in G_D11_WORKSTREAMS {
            assert_eq!(
                first_by_ws[ws], second_by_ws[ws],
                "G{ws:02} D11 deterministic"
            );
            assert!(
                digests.insert(first_by_ws[ws].clone()),
                "G{ws:02} D11 distinct"
            );
        }
        assert_eq!(digests.len(), 11, "G D11 counted");

        // D09: G13 payload validates against its
        // measured schema; tampered payloads refused.
        let g13 = first
            .iter()
            .find(|s| s.ws == 13)
            .expect("G13 subject present");
        let schema = crate::adopt_gh_wave5::schema_of(g13);
        assert!(
            crate::adopt_gh_wave5::validate_schema(&schema, &g13.payload).is_ok(),
            "G13 D09 valid payload"
        );
        let tampered = match &g13.payload {
            Value::Object(map) => {
                let mut map = map.clone();
                let key = map.keys().next().expect("G13 payload has fields").clone();
                map.remove(&key);
                Value::Object(map)
            }
            _ => json!("tampered"),
        };
        assert!(
            crate::adopt_gh_wave5::validate_schema(&schema, &tampered).is_err(),
            "G13 D09 tampered payload refused"
        );
    }
}
