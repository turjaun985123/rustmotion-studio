# Compatibility fixtures

Minimal, self-contained projects — one per supported project
format version — that pin the backward-compatibility contract:
**a project written by any released format version keeps
loading, validating, migrating, and round-tripping.**

| Fixture | Format | Exercises |
| --- | --- | --- |
| `format-v1/project.ron` | v1 | Primitives (plane + cube), one keyframe track |
| `format-v2/project.ron` | v2 | v1 surface + `camera_track` (Orbit) |
| `format-v3/project.ron` | v3 | Dialogue (no voice file), subtitle cue with karaoke words, text layer, `FadeIn` transition |
| `format-v4/project.ron` | v4 | Two scenes, 6-frame cross-scene fade overlap (54 frames total), stable uids, scene-graph group |

Rules for these files:

- **No external assets.** Primitives and text only, so the
  fixtures load anywhere with zero setup. Features that need a
  media file (characters/GLB, audio clips, image layers) are
  covered by the examples in `projects/examples/`
  (character-walk = v2, fox-dialogue = v3,
  three-scene-story = v4) — the fixtures deliberately stay
  asset-free.
- **Never modernize a fixture.** Its value is being exactly
  what that format version wrote. If a fixture stops loading,
  that is a compatibility break in the loader or migration —
  fix the code, not the fixture. The only legitimate edit is
  adding a fixture for a new format version.
- **Scene counts and durations are pinned** in
  `crates/rm-core/tests/compat_fixtures.rs` so an accidental
  edit cannot silently shrink coverage.

The tests (`cargo test -p rm-core --test compat_fixtures`, run
in CI) assert for every version from `MIN_FORMAT_VERSION` to
`CURRENT_FORMAT_VERSION`:

1. the fixture exists, loads via `Project::load`, and validates;
2. it round-trips `to_ron` → `from_ron` unchanged;
3. `migrate_to_v4` reaches the current format, validates, and
   preserves scene count and computed duration;
4. migration is idempotent and its output round-trips;
5. a future `format_version: 99` is rejected with an
   "unsupported format_version … upgrade RustMotion" error.

See `docs/COMPATIBILITY.md` for the full policy.
