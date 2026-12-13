# Migration & deprecation policy (RM-1969, RM-1974; Plan 3 D46)

## Versioning surfaces (RM-1974)
Semantic versioning applies independently to: app/CLI, project
format (`format_version` in RON), RMScript language, plugin API,
web runtime API, MCP tool surface. A breaking change in one does
not silently ride along in another's minor bump; the changelog
names the surface for every breaking entry.

Current grounded state: project format v1/v2/v3 backward
compatible, v4 multi-scene (Wave 2); newer features are rejected
in older-version files with a typed error — never silently
dropped. App v0.1.0 released; pre-1.0, minor bumps may break, but
only with a migration note below.

## Migration guide requirement (RM-1969)
Every breaking scene/script/plugin change ships with:
1. What changed and why, with before/after snippets.
2. Automated migration if mechanical (`rustmotion` command or
   script), else exact manual steps.
3. Compatibility window: how long the old form still loads, and
   the error message after removal (stable code from
   `docs/ERROR_CODES.md`).
4. A fixture: an old-format project in `tests/` compat fixtures
   that CI loads and renders (Wave 6 compat-fixture pattern), so
   the migration is proven, not described.
No migration guide + fixture = the breaking change does not merge.

## Deprecation lifecycle (D46)
1. **Announce**: changelog + docs mark the surface deprecated,
   naming the replacement and the removal version.
2. **Warn**: runtime emits a typed warning (JSON line / editor
   banner / MCP result field) — once per session per surface,
   never breaking output determinism (warnings are not frames).
3. **Window**: at least one minor release (pre-1.0) / two minor
   releases (post-1.0) between warning and removal, unless the
   surface is a security hole — then removal is immediate and the
   changelog says why.
4. **Remove**: old form fails with a stable error code pointing
   at the migration guide. Silent reinterpretation is forbidden.
5. **Record**: `docs/COMPATIBILITY.md` gains a row: surface,
   deprecated-in, removed-in, migration link.

## Three.js / external migration
Mapping and loss reporting live in `docs/WEB.md` (Three.js
migration). Principle: import reports what was lost (materials,
lights, animation features) as typed warnings; a migration that
cannot report its losses is not offered.

## Rollback
Projects are files: keep the pre-migration copy (migration tools
must write a new file or a `.bak`, never mutate in place without
a backup). App rollback = install the previous release; project
files written by a newer format version are rejected by older
apps with a typed error, so downgrade before writing new files.
