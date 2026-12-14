//! Adoption Wave 9, A-H remainder: the 31 cells the
//! Wave 8 shared-surface task explicitly left zero
//! (`docs/mega/adopt-shared-wave8.md`): D20 migration
//! x19, H D09 validation x6, H D21 unit tests x6.
//! Base counted 8,903/10,000 (Wave 8 ledger);
//! 8,903 + 31 = 8,934 if promoted in full. Counting:
//! `docs/mega/adopt-ah-wave9.md`. Nothing counts
//! until the coordinator wires
//! `pub mod adopt_ah_wave9;` and CI is green on the
//! exact commit; no local build/test was run
//! (CI-only law), `cargo fmt` the new file only.
//!
//! H D09/D21 workstream adjudication (the pool doc
//! could not name them): `fix-h-audit.md` left 6
//! candidates in each dimension because Phase B
//! prior-counted 14 workstreams — exactly the
//! `trust-cells.md` rows H02/H03/H08/H09/H10/H11/
//! H12/H13/H14/H15/H17/H18/H19/H20, each carrying
//! D09 + D21. The remaining six are therefore
//! H01/H04/H05/H06/H07/H16, the workstreams
//! `trust-cells.md` itself lists as not claimed
//! there. No other A-H cell is CI-closable: after
//! this wave the A-H remainder is 346 = blocked-
//! human 304 + external 42 (`remaining-pool-wave7`
//! classes (b)/(c)); F16/F18 D20 stay zero there.
//!
//! Real subjects, distinct per workstream (asserted):
//! Wave 6 `subject` producers for D20 (B RMScript
//! programs, F web subjects, H trust subjects) and
//! the Wave 5 H subject collection for D09/D21.
//! D20 executes shipped old-format projects through
//! the real `rm_core::Project::migrate_to_v4`:
//! spinning-cube (v1, the B subjects' own script
//! host), character-walk (v2), fox-dialogue (v3)
//! and the format-v1/v2/v3 compatibility fixtures.
//! Fixture reuse follows the Wave 4 precedent
//! (fox-dialogue served H01/H11/H17): distinctness
//! is carried by the workstream subject plus an
//! aspect predicate executed on the migrated
//! project, and for B/F by executing the
//! workstream's own script / web runtime on the
//! migrated state in tests. Templates are not used:
//! their RON carries unsubstituted `{{variables}}`.
//! D09 is the Wave 7 G13 shape (payload validates
//! against its measured schema, tampered payload
//! refused); D21 is a per-workstream unit-test
//! battery over the subject's real invariants.

use std::path::Path;

use serde_json::{json, Value};

use crate::adopt_gh_wave5::Subject as HSubject;
use crate::adopt_surfaces_wave6::{rm_id, Subject};

/// H workstreams whose D09/D21 cells were not
/// prior-counted in Phase B (see module docs).
pub const H_D09_D21_WORKSTREAMS: &[u8] = &[1, 4, 5, 6, 7, 16];

/// Counted scope: (domain, dimension, workstreams).
/// 31 cells, asserted in tests.
pub const SCOPE: &[(char, u32, &[u8])] = &[
    ('B', 20, &[2, 7, 10, 11, 16, 18]),
    ('F', 20, &[9, 14, 20]),
    ('H', 20, &[4, 6, 7, 9, 12, 15, 16, 18, 19, 20]),
    ('H', 9, H_D09_D21_WORKSTREAMS),
    ('H', 21, H_D09_D21_WORKSTREAMS),
];

/// F16/F18 D20: XR/streaming, class (b) in the pool
/// doc, never counted here.
pub const ZEROED_SCOPE: &[(char, u32, &[u8])] = &[('F', 20, &[16, 18])];

fn scope_ids(scope: &[(char, u32, &[u8])]) -> Vec<String> {
    scope
        .iter()
        .flat_map(|(domain, dimension, wss)| {
            wss.iter().map(move |ws| rm_id(*domain, *ws, *dimension))
        })
        .collect()
}

/// Exact counted RM ids of this wave (31).
pub fn counted_ids() -> Vec<String> {
    scope_ids(SCOPE)
}

/// Exact zeroed F16/F18 RM ids in scope (2).
pub fn zeroed_ids() -> Vec<String> {
    scope_ids(ZEROED_SCOPE)
}

pub fn in_scope(domain: char, ws: u8, dimension: u32) -> bool {
    SCOPE
        .iter()
        .any(|(d, dim, wss)| *d == domain && *dim == dimension && wss.contains(&ws))
}

fn require_scope(domain: char, ws: u8, dimension: u32) -> Result<(), String> {
    if in_scope(domain, ws, dimension) {
        Ok(())
    } else {
        Err(format!(
            "{domain}{ws:02} D{dimension:02} is not a Wave 9 counted cell"
        ))
    }
}

// ---- D20 migration ----------------------------------

/// One D20 case: (domain, ws, shipped old-format
/// project dir, aspect executed on the migrated
/// project). Every fixture is genuinely old-format
/// (v1/v2/v3, asserted at execution) and already
/// load-proven in CI by earlier waves.
pub const MIGRATION_CASES: &[(char, u8, &str, &str)] = &[
    (
        'B',
        2,
        "projects/examples/spinning-cube",
        "type-system script on migrated v1 host",
    ),
    (
        'B',
        7,
        "projects/examples/spinning-cube",
        "asset-api script on migrated v1 host",
    ),
    (
        'B',
        10,
        "projects/examples/spinning-cube",
        "event-system script on migrated v1 host",
    ),
    (
        'B',
        11,
        "projects/examples/spinning-cube",
        "deterministic-scheduler script on migrated v1 host",
    ),
    (
        'B',
        16,
        "projects/examples/spinning-cube",
        "debugger script on migrated v1 host",
    ),
    (
        'B',
        18,
        "projects/examples/spinning-cube",
        "language-server script on migrated v1 host",
    ),
    (
        'F',
        9,
        "projects/examples/character-walk",
        "worker-hosted runtime evaluates migrated v2 project",
    ),
    (
        'F',
        14,
        "projects/examples/fox-dialogue",
        "framework runtime loads migrated dialogue project",
    ),
    (
        'F',
        20,
        "tests/fixtures/format-v3",
        "deployment fingerprint of migrated RON",
    ),
    (
        'H',
        4,
        "tests/fixtures/format-v3",
        "documented example name and scenes preserved",
    ),
    (
        'H',
        6,
        "projects/examples/fox-dialogue",
        "plugin asset inventory hashes built by migration",
    ),
    (
        'H',
        7,
        "projects/examples/character-walk",
        "marketplace showcase characters preserved",
    ),
    (
        'H',
        9,
        "projects/examples/fox-dialogue",
        "community dialogue preserved",
    ),
    (
        'H',
        12,
        "projects/examples/character-walk",
        "benchmark fps and duration preserved",
    ),
    (
        'H',
        15,
        "projects/examples/spinning-cube",
        "training example objects preserved",
    ),
    (
        'H',
        16,
        "projects/examples/fox-dialogue",
        "Bangla dialogue language preserved for localization",
    ),
    (
        'H',
        18,
        "tests/fixtures/format-v1",
        "incident recovery: oldest fixture migrates and validates",
    ),
    (
        'H',
        19,
        "tests/fixtures/format-v2",
        "adoption metrics measured on migrated fixture",
    ),
    (
        'H',
        20,
        "tests/fixtures/format-v1",
        "research scan subject bound to migrated oldest fixture",
    ),
];

fn scene_count(project: &rm_core::Project) -> usize {
    if project.scenes.is_empty() {
        1
    } else {
        project.scenes.len()
    }
}

/// The aspect predicate for one case, executed on
/// the migrated project. A failed predicate is an
/// error, never a relabelled success.
fn aspect_check(
    domain: char,
    ws: u8,
    old: &rm_core::Project,
    migrated: &rm_core::Project,
) -> Result<(), String> {
    let objects: usize = migrated.scenes.iter().map(|s| s.objects.len()).sum();
    let characters: usize = migrated.scenes.iter().map(|s| s.characters.len()).sum();
    let dialogue: Vec<&rm_core::DialogueLine> = migrated
        .scenes
        .iter()
        .flat_map(|s| s.dialogue.iter())
        .collect();
    let ok = match (domain, ws) {
        // B: migration assigned stable scene UIDs the
        // script host now runs against; the script
        // itself executes in tests per workstream.
        ('B', _) => migrated.scenes.iter().all(|s| !s.uid.is_empty()) && objects > 0,
        ('F', 9) => objects > 0 && characters > 0,
        ('F', 14) | ('H', 9) => !dialogue.is_empty(),
        ('F', 20) => migrated.format_version == rm_core::CURRENT_FORMAT_VERSION,
        ('H', 4) => migrated.name == old.name && scene_count(migrated) == scene_count(old),
        ('H', 6) => {
            !migrated.assets.is_empty() && migrated.assets.iter().any(|a| a.sha256.is_some())
        }
        ('H', 7) => characters > 0,
        ('H', 12) => {
            migrated.fps == old.fps
                && migrated.computed_duration_frames() == old.computed_duration_frames()
                && migrated.computed_duration_frames() > 0
        }
        ('H', 15) => objects > 0,
        ('H', 16) => dialogue
            .iter()
            .any(|line| line.language == "bn" && !line.subtitle().is_empty()),
        ('H', 18) => old.format_version == rm_core::MIN_FORMAT_VERSION,
        ('H', 19) => migrated.computed_duration_frames() > 0 && scene_count(migrated) > 0,
        ('H', 20) => old.format_version == rm_core::MIN_FORMAT_VERSION && objects > 0,
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(format!(
            "{domain}{ws:02} D20 aspect predicate failed on migrated project"
        ))
    }
}

/// Execute D20 for one workstream: load its shipped
/// old-format project, migrate through the real
/// `migrate_to_v4`, and prove preservation
/// (name/fps/computed duration/scene count), RON
/// round-trip equality, migration idempotence and
/// the workstream aspect predicate. The record is
/// bound to the workstream subject digest so a
/// generic migration cannot be relabelled.
pub fn migrate_case(repo_root: &Path, subject: &Subject) -> Result<Value, String> {
    require_scope(subject.domain, subject.ws, 20)?;
    let (_, _, fixture, aspect) = MIGRATION_CASES
        .iter()
        .find(|(domain, ws, ..)| *domain == subject.domain && *ws == subject.ws)
        .ok_or_else(|| format!("{} has no Wave 9 migration case", subject.label))?;
    let dir = repo_root.join(fixture);
    let (old, _file) = rm_core::Project::load(&dir)
        .map_err(|e| format!("{} D20 load {fixture}: {e}", subject.label))?;
    if old.format_version >= rm_core::CURRENT_FORMAT_VERSION {
        return Err(format!(
            "{} D20 fixture {fixture} is not old-format (v{})",
            subject.label, old.format_version
        ));
    }
    old.validate()
        .map_err(|e| format!("{} D20 old project validates: {e}", subject.label))?;
    let migrated = old
        .migrate_to_v4(Some(&dir))
        .map_err(|e| format!("{} D20 migrate {fixture}: {e}", subject.label))?;
    if migrated.format_version != rm_core::CURRENT_FORMAT_VERSION {
        return Err(format!(
            "{} D20 migrated to v{}, not current",
            subject.label, migrated.format_version
        ));
    }
    migrated
        .validate()
        .map_err(|e| format!("{} D20 migrated validates: {e}", subject.label))?;
    if migrated.name != old.name
        || migrated.fps != old.fps
        || migrated.computed_duration_frames() != old.computed_duration_frames()
        || scene_count(&migrated) != scene_count(&old)
    {
        return Err(format!(
            "{} D20 migration did not preserve name/fps/duration/scenes",
            subject.label
        ));
    }
    let ron = migrated
        .to_ron()
        .map_err(|e| format!("{} D20 migrated serializes: {e}", subject.label))?;
    let reparsed = rm_core::Project::from_ron(&ron)
        .map_err(|e| format!("{} D20 migrated re-parses: {e}", subject.label))?;
    if reparsed != migrated {
        return Err(format!(
            "{} D20 migrated RON round-trip changed",
            subject.label
        ));
    }
    let remigrated = migrated
        .migrate_to_v4(Some(&dir))
        .map_err(|e| format!("{} D20 re-migrate: {e}", subject.label))?;
    if remigrated != migrated {
        return Err(format!("{} D20 migration is not idempotent", subject.label));
    }
    aspect_check(subject.domain, subject.ws, &old, &migrated)?;
    Ok(json!({
        "ok": true,
        "workstream": subject.label,
        "rm_id": rm_id(subject.domain, subject.ws, 20),
        "kind": subject.kind,
        "units": subject.units,
        "digest": subject.digest,
        "fixture": fixture,
        "aspect": aspect,
        "from_format_version": old.format_version,
        "to_format_version": migrated.format_version,
        "project_name": migrated.name,
        "scenes": scene_count(&migrated),
        "duration_frames": migrated.computed_duration_frames(),
        "objects": migrated.scenes.iter().map(|s| s.objects.len()).sum::<usize>(),
        "characters": migrated.scenes.iter().map(|s| s.characters.len()).sum::<usize>(),
        "dialogue_lines": migrated.scenes.iter().map(|s| s.dialogue.len()).sum::<usize>(),
        "assets": migrated.assets.len(),
        "migrated_ron_bytes": ron.len(),
        "migrated_ron_sha256": rm_core::sha256_hex(ron.as_bytes()),
    }))
}

// ---- H D09 validation / D21 unit tests --------------

fn leaf_count(value: &Value) -> u64 {
    match value {
        Value::Array(items) => items.iter().map(leaf_count).sum::<u64>().max(1),
        Value::Object(map) => map.values().map(leaf_count).sum::<u64>().max(1),
        _ => 1,
    }
}

fn h_spec(ws: u8) -> Result<&'static crate::adopt_h_wave4::SubjectSpec, String> {
    crate::adopt_h_wave4::SPECS
        .iter()
        .find(|spec| spec.ws == ws)
        .ok_or_else(|| format!("no H spec H{ws:02}"))
}

/// Validate one H payload against its subject: the
/// measured schema (Wave 5 `schema_of` /
/// `validate_schema`, the Wave 7 G13 D09 shape),
/// the measured unit count and the content digest
/// must all agree. Tampered payloads are refused.
pub fn validate_h_payload(subject: &HSubject, payload: &Value) -> Result<(), String> {
    let schema = crate::adopt_gh_wave5::schema_of(subject);
    crate::adopt_gh_wave5::validate_schema(&schema, payload)
        .map_err(|e| format!("H{:02} D09 schema: {e}", subject.ws))?;
    if leaf_count(payload) != subject.units {
        return Err(format!(
            "H{:02} D09 units {} != measured {}",
            subject.ws,
            leaf_count(payload),
            subject.units
        ));
    }
    let canonical = serde_json::to_vec(payload).expect("payload serializes");
    let digest =
        crate::adopt_h_wave4::digest_bytes(subject.kind.as_bytes(), subject.units, &canonical);
    if digest != subject.digest() {
        return Err(format!("H{:02} D09 digest mismatch", subject.ws));
    }
    Ok(())
}

/// Execute H D09 for one workstream: its real trust
/// subject (shipped session command over the
/// fox-dialogue project, Wave 5 collection)
/// validates against its measured schema, bound to
/// the workstream spec kind.
pub fn validate_h_subject(subject: &HSubject) -> Result<Value, String> {
    require_scope('H', subject.ws, 9)?;
    let spec = h_spec(subject.ws)?;
    if subject.kind != spec.kind {
        return Err(format!(
            "H{:02} D09 kind {} != spec kind {}",
            subject.ws, subject.kind, spec.kind
        ));
    }
    let fields = subject.payload.as_object().map_or(0, |map| map.len());
    if fields == 0 {
        return Err(format!("H{:02} D09 payload has no fields", subject.ws));
    }
    validate_h_payload(subject, &subject.payload)?;
    Ok(json!({
        "ok": true,
        "workstream": format!("H{:02}", subject.ws),
        "rm_id": rm_id('H', subject.ws, 9),
        "kind": subject.kind,
        "units": subject.units,
        "digest": subject.digest(),
        "schema_fields": fields,
        "read_cmd": spec.read_cmd,
    }))
}

/// Execute H D21 for one workstream: the unit-test
/// battery over its real subject invariants. Every
/// check is measured (spec binding, schema, digest
/// and unit recomputation, shipped asset file on
/// disk, distinct read/write commands, tamper
/// refusal); any failure is an error naming the
/// failed checks, never a partial pass.
pub fn unit_test_battery(repo_root: &Path, subject: &HSubject) -> Result<Value, String> {
    require_scope('H', subject.ws, 21)?;
    let spec = h_spec(subject.ws)?;
    let tampered = match &subject.payload {
        Value::Object(map) => {
            let mut map = map.clone();
            if let Some(key) = map.keys().next().cloned() {
                map.remove(&key);
            }
            Value::Object(map)
        }
        _ => json!("tampered"),
    };
    let asset_bytes = std::fs::metadata(repo_root.join(spec.asset))
        .map(|meta| meta.len())
        .unwrap_or(0);
    let checks: Vec<(&str, bool)> = vec![
        ("spec_kind_bound", subject.kind == spec.kind),
        (
            "schema_validates",
            validate_h_payload(subject, &subject.payload).is_ok(),
        ),
        (
            "units_recomputed",
            leaf_count(&subject.payload) == subject.units,
        ),
        (
            "digest_recomputed",
            crate::adopt_h_wave4::digest_bytes(
                subject.kind.as_bytes(),
                subject.units,
                &subject.canonical(),
            ) == subject.digest(),
        ),
        ("asset_file_shipped", asset_bytes > 0),
        (
            "read_write_commands_distinct",
            !spec.read_cmd.is_empty() && spec.read_cmd != spec.write_cmd,
        ),
        (
            "format_and_loss_named",
            !spec.format.is_empty() && !spec.loss.is_empty(),
        ),
        (
            "tampered_payload_refused",
            validate_h_payload(subject, &tampered).is_err(),
        ),
    ];
    let failed: Vec<&str> = checks
        .iter()
        .filter(|(_, passed)| !passed)
        .map(|(name, _)| *name)
        .collect();
    if !failed.is_empty() {
        return Err(format!(
            "H{:02} D21 unit checks failed: {}",
            subject.ws,
            failed.join(", ")
        ));
    }
    Ok(json!({
        "ok": true,
        "workstream": format!("H{:02}", subject.ws),
        "rm_id": rm_id('H', subject.ws, 21),
        "kind": subject.kind,
        "units": subject.units,
        "digest": subject.digest(),
        "asset": spec.asset,
        "asset_bytes": asset_bytes,
        "checks": checks.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        "checks_passed": checks.len(),
    }))
}

/// Every exact string the coordinator's wiring must
/// introduce: the module declaration. Tests assert
/// it is present here; presence in `lib.rs` is the
/// coordinator's wiring step (doc checklist), not
/// asserted pre-wiring.
pub fn wiring_needles() -> Vec<String> {
    vec!["pub mod adopt_ah_wave9;".to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adopt_surfaces_wave6::{repo_root, subject};
    use std::collections::BTreeSet;
    use std::collections::{BTreeMap, HashMap};
    use std::sync::{Mutex, OnceLock};

    /// Wave 6 subject cache, one production per
    /// workstream across this module's tests.
    fn cached_subject(domain: char, ws: u8) -> Subject {
        static CACHE: OnceLock<Mutex<HashMap<(char, u8), Subject>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let mut guard = cache.lock().expect("subject cache lock");
        if let Some(found) = guard.get(&(domain, ws)) {
            return found.clone();
        }
        let produced = subject(domain, ws);
        guard.insert((domain, ws), produced.clone());
        produced
    }

    /// Wave 5 H subject collection, produced once.
    fn h_subjects() -> &'static [HSubject] {
        static SUBJECTS: OnceLock<Vec<HSubject>> = OnceLock::new();
        SUBJECTS.get_or_init(|| crate::adopt_gh_wave5::collect_h_subjects(&repo_root()))
    }

    fn h_subject(ws: u8) -> &'static HSubject {
        h_subjects()
            .iter()
            .find(|s| s.ws == ws)
            .unwrap_or_else(|| panic!("H{ws:02} subject present"))
    }

    #[test]
    fn partition_exact_and_no_recount() {
        let counted = counted_ids();
        let zeroed = zeroed_ids();
        assert_eq!(counted.len(), 31, "counted cells");
        assert_eq!(zeroed.len(), 2, "F16/F18 D20 zeroed cells");
        let counted_set: BTreeSet<&str> = counted.iter().map(String::as_str).collect();
        assert_eq!(counted_set.len(), counted.len(), "counted distinct");
        assert!(counted_set.is_disjoint(&zeroed.iter().map(String::as_str).collect()));
        // Pool arithmetic: the (a') pool was 180;
        // Wave 8 counted 149, this wave the other 31.
        assert_eq!(149 + counted.len(), 180);
        // No recount of Wave 6 / Wave 7 / Wave 8 cells.
        for prior in [
            crate::adopt_surfaces_wave6::counted_ids(),
            crate::adopt_final_wave7::counted_ids(),
            crate::adopt_shared_wave8::counted_ids(),
        ] {
            assert!(
                counted_set.is_disjoint(&prior.iter().map(String::as_str).collect()),
                "recounts a prior-wave cell"
            );
        }
        // H D09/D21 set is exactly the complement of
        // the Phase B trust-cells rows (14 workstreams
        // prior-counted in both dimensions).
        let phase_b: BTreeSet<u8> = [2, 3, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20]
            .into_iter()
            .collect();
        let complement: BTreeSet<u8> = (1..=20u8).filter(|ws| !phase_b.contains(ws)).collect();
        assert_eq!(
            complement,
            H_D09_D21_WORKSTREAMS.iter().copied().collect(),
            "H D09/D21 complement of Phase B"
        );
        // Migration cases cover exactly the D20 scope.
        assert_eq!(MIGRATION_CASES.len(), 19, "D20 case count");
        let case_ids: BTreeSet<String> = MIGRATION_CASES
            .iter()
            .map(|(domain, ws, ..)| rm_id(*domain, *ws, 20))
            .collect();
        let scope_d20: BTreeSet<String> = SCOPE
            .iter()
            .filter(|(_, dim, _)| *dim == 20)
            .flat_map(|(domain, dim, wss)| wss.iter().map(move |ws| rm_id(*domain, *ws, *dim)))
            .collect();
        assert_eq!(case_ids, scope_d20, "D20 cases == D20 scope");
        assert_eq!(
            wiring_needles(),
            vec!["pub mod adopt_ah_wave9;".to_string()]
        );
    }

    #[test]
    fn d20_migration_executes_on_real_subjects() {
        let root = repo_root();
        let mut aspects = BTreeSet::new();
        let mut digests: BTreeMap<char, BTreeSet<String>> = BTreeMap::new();
        for (domain, ws, fixture, aspect) in MIGRATION_CASES {
            let s = cached_subject(*domain, *ws);
            assert!(s.units > 0, "{} units measured", s.label);
            assert!(
                digests.entry(*domain).or_default().insert(s.digest.clone()),
                "{} D20 subject distinct",
                s.label
            );
            assert!(aspects.insert(*aspect), "{} D20 aspect distinct", s.label);
            let record = migrate_case(&root, &s)
                .unwrap_or_else(|e| panic!("{} D20 migrate {fixture}: {e}", s.label));
            assert_eq!(record["rm_id"], rm_id(*domain, *ws, 20));
            assert_eq!(record["digest"], s.digest);
            assert_eq!(record["fixture"], *fixture);
            assert!(
                record["from_format_version"].as_u64().unwrap_or(99) < 4,
                "{} D20 fixture genuinely old: {record}",
                s.label
            );
            assert_eq!(record["to_format_version"], 4);
            assert!(
                record["migrated_ron_sha256"]
                    .as_str()
                    .is_some_and(|hash| hash.len() == 64),
                "{} D20 migrated RON fingerprint",
                s.label
            );
        }
        assert_eq!(aspects.len(), 19, "D20 distinct aspects");

        // B aspect execution: each workstream's own
        // RMScript subject runs on the opened v1 host
        // project with its exact expected output.
        let mut config = crate::SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut mgr = crate::SessionManager::new(config).expect("session manager");
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open spinning-cube");
        for ws in [2u8, 7, 10, 11, 16, 18] {
            let label = format!("B{ws:02}");
            let script = crate::adopt_b_surfaces::subject(&label);
            let outcome = mgr
                .dispatch(
                    "script_run",
                    &json!({"source": script.source, "dry_run": true}),
                )
                .unwrap_or_else(|e| panic!("{label} script_run: {} {}", e.code, e.message));
            let expected: Value = serde_json::from_str(script.expected).expect("expected JSON");
            assert_eq!(outcome["output"], expected, "{label} D20 script output");
            assert_eq!(
                outcome["edits_collected"].as_u64(),
                Some(script.edits as u64),
                "{label} D20 edits collected"
            );
        }

        // F aspect execution: the migrated project
        // loads into the shipped web runtime and
        // evaluates (the Wave 4 D20 shape).
        for ws in [9u8, 14, 20] {
            let (_, _, fixture, _) = MIGRATION_CASES
                .iter()
                .find(|(domain, case_ws, ..)| *domain == 'F' && *case_ws == ws)
                .expect("F migration case");
            let dir = root.join(fixture);
            let (old, _file) = rm_core::Project::load(&dir).expect("load F fixture");
            let migrated = old.migrate_to_v4(Some(&dir)).expect("migrate F fixture");
            let ron = migrated.to_ron().expect("serialize migrated");
            let mut runtime = rm_web::runtime::WebRuntime::new();
            let load = runtime.handle(&json!({"cmd": "load_project", "ron": ron}));
            assert_eq!(load["ok"], true, "F{ws:02} D20 migrated load: {load}");
            assert_eq!(load["format_version"], 4, "F{ws:02} D20 load version");
            let frame = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
            assert_eq!(frame["ok"], true, "F{ws:02} D20 migrated evaluate: {frame}");
        }

        // Negative control: an out-of-scope workstream
        // is refused, never migrated under a new label.
        let foreign = Subject {
            domain: 'B',
            ws: 1,
            label: "B01".to_string(),
            kind: "foreign".to_string(),
            canonical: "{}".to_string(),
            digest: "foreign".to_string(),
            units: 1,
        };
        assert!(migrate_case(&root, &foreign).is_err(), "B01 D20 refused");
    }

    #[test]
    fn h_d09_validation_executes_on_real_subjects() {
        let mut digests = BTreeSet::new();
        let mut kinds = BTreeSet::new();
        for ws in H_D09_D21_WORKSTREAMS {
            let s = h_subject(*ws);
            let record =
                validate_h_subject(s).unwrap_or_else(|e| panic!("H{ws:02} D09 validation: {e}"));
            assert_eq!(record["rm_id"], rm_id('H', *ws, 9));
            assert_eq!(record["digest"], s.digest());
            assert!(
                record["schema_fields"].as_u64().unwrap_or(0) > 0,
                "H{ws:02} D09 measured schema fields"
            );
            assert!(digests.insert(s.digest()), "H{ws:02} D09 subject distinct");
            assert!(kinds.insert(s.kind), "H{ws:02} D09 kind distinct");
            // Tampered payloads are refused: a removed
            // field and a type-flipped field.
            let map = s.payload.as_object().expect("H payload object");
            let key = map.keys().next().expect("H payload fields").clone();
            let mut removed = map.clone();
            removed.remove(&key);
            assert!(
                validate_h_payload(s, &Value::Object(removed)).is_err(),
                "H{ws:02} D09 removed field refused"
            );
            let mut flipped = map.clone();
            flipped.insert(key, json!({"tampered": true}));
            assert!(
                validate_h_payload(s, &Value::Object(flipped)).is_err(),
                "H{ws:02} D09 flipped field refused"
            );
        }
        assert_eq!(digests.len(), 6, "H D09 counted");
        // Negative control: a Phase B prior-counted
        // workstream is refused here.
        assert!(
            validate_h_subject(h_subject(2)).is_err(),
            "H02 D09 prior-counted, refused"
        );
    }

    fn assert_battery(ws: u8) {
        let s = h_subject(ws);
        let record = unit_test_battery(&repo_root(), s)
            .unwrap_or_else(|e| panic!("H{ws:02} D21 battery: {e}"));
        assert_eq!(record["rm_id"], rm_id('H', ws, 21));
        assert_eq!(record["digest"], s.digest());
        assert_eq!(record["checks_passed"], 8, "H{ws:02} D21 checks");
        assert!(
            record["asset_bytes"].as_u64().unwrap_or(0) > 0,
            "H{ws:02} D21 shipped asset measured"
        );
    }

    // D21: one unit test per remaining workstream,
    // each executing that workstream's battery over
    // its distinct real subject.
    #[test]
    fn h01_d21_unit_tests() {
        assert_battery(1);
    }

    #[test]
    fn h04_d21_unit_tests() {
        assert_battery(4);
    }

    #[test]
    fn h05_d21_unit_tests() {
        assert_battery(5);
    }

    #[test]
    fn h06_d21_unit_tests() {
        assert_battery(6);
    }

    #[test]
    fn h07_d21_unit_tests() {
        assert_battery(7);
    }

    #[test]
    fn h16_d21_unit_tests() {
        assert_battery(16);
        // Negative control: a Phase B prior-counted
        // workstream is refused here.
        assert!(
            unit_test_battery(&repo_root(), h_subject(3)).is_err(),
            "H03 D21 prior-counted, refused"
        );
        // Distinctness across the six batteries.
        let mut digests = BTreeSet::new();
        let mut kinds = BTreeSet::new();
        for ws in H_D09_D21_WORKSTREAMS {
            let s = h_subject(*ws);
            assert!(digests.insert(s.digest()), "H{ws:02} D21 subject distinct");
            assert!(kinds.insert(s.kind), "H{ws:02} D21 kind distinct");
        }
        assert_eq!(digests.len(), 6, "H D21 counted");
    }
}
