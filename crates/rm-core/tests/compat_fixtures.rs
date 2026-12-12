//! Format compatibility fixtures (Wave 6).
//!
//! Every historical project format version has a minimal,
//! self-contained fixture under `tests/fixtures/format-vN/`
//! (primitives only, no external assets). These tests are the
//! contract that old projects keep working: each fixture must
//! load, validate, migrate to the current format, and round-trip
//! through RON serialization without losing its scene count or
//! duration. A future format version must be rejected with an
//! upgrade error, never guessed at.
//!
//! If a fixture stops loading, that is a compatibility break —
//! fix the loader/migration, not the fixture. See
//! `tests/fixtures/README.md` and `docs/COMPATIBILITY.md`.

use std::path::PathBuf;

use rm_core::{Project, ProjectError, CURRENT_FORMAT_VERSION, MIN_FORMAT_VERSION};

fn fixture_dir(version: u32) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(format!("format-v{version}"))
}

/// Single-scene projects (v1–v3, and v4 without `scenes`) count
/// as one scene; migration wraps them into a one-scene sequence.
fn scene_count(project: &Project) -> usize {
    if project.scenes.is_empty() {
        1
    } else {
        project.scenes.len()
    }
}

fn load_fixture(version: u32) -> Project {
    let dir = fixture_dir(version);
    let (project, file) = Project::load(&dir)
        .unwrap_or_else(|e| panic!("format-v{version} fixture must load ({dir:?}): {e}"));
    assert_eq!(
        file.file_name().and_then(|n| n.to_str()),
        Some("project.ron"),
        "fixture loader resolved an unexpected file"
    );
    assert_eq!(
        project.format_version, version,
        "format-v{version} fixture declares a different format_version"
    );
    project
        .validate()
        .unwrap_or_else(|e| panic!("format-v{version} fixture must validate: {e}"));
    project
}

#[test]
fn every_supported_format_version_has_a_fixture() {
    for version in MIN_FORMAT_VERSION..=CURRENT_FORMAT_VERSION {
        let ron = fixture_dir(version).join("project.ron");
        assert!(
            ron.is_file(),
            "missing compatibility fixture {ron:?}; every supported \
             format version needs one (see tests/fixtures/README.md)"
        );
    }
}

#[test]
fn fixtures_load_validate_migrate_and_round_trip() {
    for version in MIN_FORMAT_VERSION..=CURRENT_FORMAT_VERSION {
        let project = load_fixture(version);
        let scenes_before = scene_count(&project);
        let duration_before = project.computed_duration_frames();
        assert_eq!(
            project.duration_frames, duration_before,
            "format-v{version}: duration_frames disagrees with computed total"
        );

        // The fixture as authored round-trips through RON.
        let serialized = project
            .to_ron()
            .unwrap_or_else(|e| panic!("format-v{version} must serialize: {e}"));
        let reparsed = Project::from_ron(&serialized)
            .unwrap_or_else(|e| panic!("format-v{version} round-trip must parse: {e}"));
        assert_eq!(
            reparsed, project,
            "format-v{version} changed across a serialize/parse round-trip"
        );

        // Migration to the current format preserves shape.
        let migrated = project
            .migrate_to_v4(None)
            .unwrap_or_else(|e| panic!("format-v{version} must migrate to v4: {e}"));
        assert_eq!(migrated.format_version, CURRENT_FORMAT_VERSION);
        migrated
            .validate()
            .unwrap_or_else(|e| panic!("migrated format-v{version} must validate: {e}"));
        assert_eq!(
            scene_count(&migrated),
            scenes_before,
            "format-v{version} scene count changed during migration"
        );
        assert_eq!(
            migrated.computed_duration_frames(),
            duration_before,
            "format-v{version} duration changed during migration"
        );
        assert_eq!(migrated.duration_frames, duration_before);
        assert_eq!(migrated.name, project.name);
        assert_eq!(migrated.fps, project.fps);

        // Migration is idempotent and its output round-trips too:
        // this is the file a save-after-migrate would write.
        let remigrated = migrated
            .migrate_to_v4(None)
            .unwrap_or_else(|e| panic!("re-migrating format-v{version} must work: {e}"));
        assert_eq!(
            remigrated, migrated,
            "format-v{version} migration is not idempotent"
        );
        let migrated_ron = migrated.to_ron().expect("migrated project serializes");
        let migrated_reparsed =
            Project::from_ron(&migrated_ron).expect("migrated project re-parses");
        assert_eq!(
            migrated_reparsed, migrated,
            "migrated format-v{version} changed across a round-trip"
        );
    }
}

#[test]
fn fixture_scene_counts_and_durations_are_pinned() {
    // Pinned so an accidental fixture edit cannot silently shrink
    // what the compatibility contract covers.
    let expected: [(u32, usize, u64); 4] = [
        (1, 1, 60),
        (2, 1, 60),
        (3, 1, 60),
        // 30 + 30 frames minus a 6-frame cross-scene overlap.
        (4, 2, 54),
    ];
    for (version, scenes, duration) in expected {
        let project = load_fixture(version);
        assert_eq!(scene_count(&project), scenes, "format-v{version} scenes");
        assert_eq!(
            project.computed_duration_frames(),
            duration,
            "format-v{version} duration"
        );
    }
}

#[test]
fn future_format_version_is_rejected_with_upgrade_error() {
    let text = std::fs::read_to_string(fixture_dir(1).join("project.ron"))
        .expect("v1 fixture is readable");
    let future = text.replacen("format_version: 1", "format_version: 99", 1);
    assert_ne!(future, text, "fixture must declare format_version: 1");

    let error = Project::from_ron(&future).expect_err("format v99 must be rejected");
    assert!(
        matches!(error, ProjectError::Validation(_)),
        "future version must be a validation error, got: {error}"
    );
    let message = error.to_string();
    assert!(
        message.contains("unsupported format_version 99"),
        "error must name the unsupported version, got: {message}"
    );
    assert!(
        message.contains("upgrade"),
        "error must tell the user to upgrade, got: {message}"
    );
}
