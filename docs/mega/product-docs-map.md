# Documentation map, versioning, search, checks (RM-1961..RM-1968, RM-1970..RM-1972)

## Map: where each guide lives (existing docs, not duplicates)

| Item | Guide | Canonical file |
| --- | --- | --- |
| RM-1961 | Architecture, crate boundaries, session flow | `docs/ARCHITECTURE.md`, `docs/WORLD_MODEL.md` |
| RM-1962 | RMScript language + stdlib | `docs/RMSCRIPT.md`, `docs/RMSCRIPT_COOKBOOK.md` |
| RM-1963 | Rust/CLI/MCP/web API references | `docs/CLI_REFERENCE.md`, `docs/MCP.md`, `docs/WEB.md`, crate docs |
| RM-1964 | Editor: viewport, timeline, rigging, render | `docs/EDITOR.md`, `docs/VIEWPORT.md` |
| RM-1965 | Rigging & character animation | `docs/RIGGING.md`, `docs/CHARACTER_ANIMATION.md`, `docs/CHARACTER.md`, `docs/ANIMATION.md` |
| RM-1966 | Web runtime & Three.js migration | `docs/WEB.md` |
| RM-1967 | Production delivery: video/audio/subtitles | `docs/EXPORT.md`, `docs/AUDIO.md`, `docs/SUBTITLES.md`, `docs/FINISHING.md` |
| RM-1968 | Security & governance for agent studios | `docs/MCP.md` (scope/audit), `docs/PLUGINS.md` (capabilities), `product-community-governance.md` |
| — | Install / first render | `docs/INSTALLATION.md`, `docs/GETTING_STARTED.md`, `docs/mega/product-tutorial-first-render.md` (+BN) |
| — | Format & compatibility | `docs/PROJECT_FORMAT.md`, `docs/COMPATIBILITY.md` |
| — | Errors | `docs/ERROR_CODES.md`, `docs/TROUBLESHOOTING.md` |
| — | Collaboration/workers/camera/sim/assets | `docs/COLLABORATION.md`, `docs/WORKERS.md`, `docs/CAMERA_SYSTEM.md`, `docs/SIMULATION.md`, `docs/ASSETS.md` |
| — | Product/community/policy (this slice) | `docs/mega/product-*.md`, index in `product-cells.md` |

Rule: one canonical file per topic; mega docs link, never copy
reference content. If two files disagree, the one named here wins
and the other gets a fix in the same PR.

## Versioned + offline docs (RM-1970)
- Docs version = release tag. Each release records the docs tree
  hash in its manifest (RM-1999); `CHANGELOG.md` notes doc-only
  changes under the release they shipped with.
- Offline-readable: the whole `docs/` tree is plain Markdown in
  the repo/tarball — no CDN fonts, no remote images required to
  read it. Any future HTML build must embed assets locally and
  work from `file://`.
- Unreleased behaviour is labelled with its wave/ledger state;
  never document a flag as shipped before CI proves it.

## Search & cross-linking (RM-1971)
- Until a docs site exists: search = repo search over `docs/`;
  every mega doc starts with its RM ids so `grep -r RM-19 docs/`
  is the index. Cross-links are relative paths, checked below.
- A future docs site must index headings + RM ids, work offline,
  and keep Bangla pages searchable (Unicode, no transliteration
  requirement).

## Automated doc checks (RM-1972) — specification
To be wired in CI by the fix/integration phase (not present yet;
do not claim otherwise):
1. Broken-link check: every relative Markdown link in `docs/` and
   README resolves to an existing file; anchors checked where
   the target is Markdown.
2. Stale-example check: every `rustmotion …` command block in
   tutorials is extracted and its subcommand/flags validated
   against `docs/CLI_REFERENCE.md` (or `--help` output in CI).
3. Schema-drift check: template manifests in `templates/*/`
   validate; variables used == variables declared (already
   enforced by template validation — CI must run it for all ids).
4. Claim check: docs may not contain GPU performance numbers
   unless the ledger records the measurement; grep gate for
   fps claims outside llvmpipe-labelled contexts.
Acceptance: a deliberately broken link fails CI; fixing it passes.
