# Compatibility policy

What RustMotion Studio promises to keep working, and how to
verify a release before trusting it. Format details live in
[PROJECT_FORMAT.md](PROJECT_FORMAT.md); this document is the
policy around them.

## Project format (v1–v4)

This build reads `format_version` **1 through 4**
(`MIN_FORMAT_VERSION = 1`, `CURRENT_FORMAT_VERSION = 4` in
`rm-core`) and rejects anything outside that range.

| Format | Added | Load | Render | Migrate to v4 | Save |
| --- | --- | --- | --- | --- | --- |
| v1 | Primitives, keyframe tracks, camera, lights | ✅ | ✅ | ✅ | Written back as authored until migrated |
| v2 | Characters/actions (glTF), camera tracks | ✅ | ✅ | ✅ | Same |
| v3 | Audio, dialogue, subtitles, overlay layers, transitions | ✅ | ✅ | ✅ | Same |
| v4 | Multi-scene sequences, cross-scene transitions, stable uids, groups, hashed asset inventory | ✅ | ✅ | — (current) | ✅ |

Rules that make this a contract rather than a hope:

- **Older projects load and render unchanged.** There is no
  silent auto-rewrite of your file. Newer fields default-fill
  on load; the authoring surface you wrote stays valid.
- **Newer features in an older-version file are rejected** with
  a named error ("… require format_version 2/3/4"), never
  silently ignored. Bumping `format_version` is the whole
  migration for additive features.
- **Future versions are rejected.** `format_version: 99` fails
  with "unsupported format_version 99 (this build reads
  versions 1..=4); upgrade RustMotion to open newer projects".
  Loaders never guess at a schema they do not know.
- **Migration is explicit and lossless in shape.**
  `rustmotion migrate <project>` (library:
  `Project::migrate_to_v4`) wraps a single-scene project as
  `scene-1`, assigns deterministic stable uids, and builds the
  hashed asset inventory. Scene count and computed duration
  are preserved; migration is idempotent; the write is atomic
  with read-back verification. Downgrading exists only for
  one-scene v4 projects (`downgrade_to_v3`); multi-scene
  projects refuse with a named error instead of dropping
  scenes.
- **Additive fields do not bump the version.** Wave 3's look
  settings (PBR, shadows, post, fog, render profiles) and
  Wave 4's markers/regions are optional v4 fields with legacy
  defaults: a project without them renders exactly as before.
  A version bump is reserved for changes an older loader would
  misinterpret.
- **The contract is tested.** `tests/fixtures/format-v1..v4/`
  hold a minimal, asset-free project per version;
  `crates/rm-core/tests/compat_fixtures.rs` proves each one
  loads, validates, migrates, and round-trips, and that v99 is
  rejected. If a fixture breaks, the loader is wrong — see
  `tests/fixtures/README.md`.

## Plugin API (`api_version = 1`)

Plugins declare `"api_version": 1` in `plugin.json`
([PLUGINS.md](PLUGINS.md)). Negotiation is exact-match, not
range-based:

- A manifest with any other `api_version` is **listed with a
  warning and refused at run time** — it is never executed
  against a protocol it did not declare.
- Broken manifests land in a `warnings` list; one bad plugin
  never hides the rest.
- Capability declarations (`read` / `write` / `export`) are
  enforced per callback before dispatch; undeclared commands,
  nested `plugin_run`, and `project_open` are denied.

When `api_version` 2 ships, version 1 plugins keep running
until a release notes entry says otherwise (see deprecation
policy below); the host will advertise both during the overlap.

## MCP protocol

The MCP server (`rustmotion-mcp`, [MCP.md](MCP.md)) negotiates
honestly: it supports protocol revisions **2025-06-18**,
**2025-03-26**, and **2024-11-05**, echoes the client's
version when supported, and otherwise answers with its newest
supported revision so the client can decide. Tool names and
the structured error shape (`code` / `message` / `hint` /
`details`) are stable within a major release; new tools and
new optional fields are additive.

## Versioning and deprecation

RustMotion Studio follows [Semantic Versioning](https://semver.org/)
(see [CHANGELOG.md](../CHANGELOG.md)):

- **Patch** (0.1.x): bug fixes only; no format, plugin, or MCP
  surface change.
- **Minor** (0.x.0 while pre-1.0): additive features. A new
  project format version, plugin `api_version`, or MCP tool
  may appear; everything previously supported keeps working.
- **Major** (x.0.0; while pre-1.0, a minor bump may carry the
  breaking change, called out at the top of its changelog
  entry): the only place support is dropped.

Deprecation process: a surface slated for removal is marked
deprecated in the changelog and docs for at least one minor
release before removal, with the replacement named. Project
format versions are exempt from removal pressure by design —
dropping read support for a shipped format version would
orphan user projects, so it requires a major release and a
migration path that ships *before* the drop.

## Verifying a release (SBOM + provenance)

Every tagged release attaches, alongside the CLI tarball and
editor bundles:

- `sbom.cdx.json` — a CycloneDX 1.5 software bill of materials
  generated by `scripts/sbom.py` from `Cargo.lock`,
  `editor/src-tauri/Cargo.lock`, and
  `editor/package-lock.json` (package URLs `pkg:cargo/…` and
  `pkg:npm/…`, hashes where the lockfiles provide them). It is
  deterministic: identical lockfiles produce a byte-identical
  SBOM, and its only timestamp comes from `SOURCE_DATE_EPOCH`
  (the tagged commit's time).
- A keyless Sigstore **build-provenance attestation** for every
  asset (SBOM included), produced by
  `actions/attest-build-provenance` in the release job — the
  only job holding `id-token: write` / `attestations: write`.
- `SHA256SUMS` covering every asset except itself, computed
  after attestation so it covers the SBOM too.

Verify a download:

```sh
# 1. Checksums
sha256sum -c SHA256SUMS

# 2. Provenance: proves the asset was built by this repo's
#    release workflow from the tagged source.
gh attestation verify rustmotion-<version>-linux-x86_64.tar.gz \
  --repo turjaun985123/rustmotion-studio
```

The CLI tarball is packaged deterministically (sorted entries,
root ownership, `SOURCE_DATE_EPOCH` mtimes, `gzip -n`, and
`--remap-path-prefix` so build-machine paths do not leak into
binaries). That makes rebuilds comparable; it is not a promise
of bit-identical output across different toolchains or runner
images — the attestation is the trust anchor, the SBOM is the
inventory, and `SHA256SUMS` is the quick integrity check.
