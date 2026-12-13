# Dimension surfaces pack — D04–D08 / D26–D30 cell map (Phase A write-all)

Branch `mega/surfaces` off `mega-write-all` (1b4d318). Scope:
the ten *surface* dimensions of `analysis/plan-3/00-dimensions.md`
applied cross-cutting to all 160 workstreams (domains A–H × 20,
RM-2001..RM-10000): 160 × 10 = **1,600 cells**.

**Status honesty: code-exists ≠ closed, and descriptor ≠ surface.**
Every cell in this pack is `model_only`: a pure-logic descriptor
contract plus validation and tests, not yet wired into
`crates/rm-session/src/lib.rs`, not compiled or CI-verified (no
local builds; GitHub Actions is the judge), and not evidence that
any command/MCP tool/editor panel/CLI subcommand/web surface
exists. `surface_matrix::SurfaceCell::promote` enforces the only
honest path upward: `model_only → wired` (cross-checked against
the live registry/editor/CLI/web surface) `→ ci_verified` (CI
green on the wiring commit) `→ closed` (ledger), one gate at a
time, each with named evidence. Phase B does the wiring; until
then verified-or-above is **0 of 1,600**.

This pack complements the domain packs (agent/script/render/rig/
editor/web/pipeline/plugin/product/security/trust/perf): those
model each domain's substance; this pack models the *uniform
surface contract* every workstream owes, so Phase B can check
parity mechanically instead of by eyeballing 160 hand-written
surfaces. Where a domain pack or the live system already has a
richer real surface, the default descriptor here is the floor to
replace, never a claim to re-count.

## Files

| File | Lines | Tests | Dimensions | Contents |
| --- | ---: | ---: | --- | --- |
| `crates/rm-session/src/surface_catalog.rs` | 481 | 5 | all | 160-workstream catalog transcribed from plan-3 domain docs, dimension definitions + required proof, cell RM math + reverse mapping, catalog structural validation |
| `crates/rm-session/src/surface_command.rs` | 536 | 6 | D04, D07 | Command descriptor (args/result/events/capability/approval/undo/journal invariants mirroring `registry.rs` + `journal.rs`), MCP mirror descriptor + rm-mcp-shaped `inputSchema`, default inspect/apply pair, registry cross-check (present vs missing) |
| `crates/rm-session/src/surface_script_editor.rs` | 471 | 6 | D05, D06 | RMScript surface (module path, typed signatures, capability ≤ command, example lint incl. forbidden host access), editor surface (placement, aria label, keyboard paths, empty/error/loading contracts, RM-1600 no-UI-only-mutation rule) |
| `crates/rm-session/src/surface_io.rs` | 513 | 5 | D08, D29, D30 | Import/export format rows (fidelity, named losses, round-trip verdicts, loss-report surface), CLI descriptor (kebab subcommand, `--json`, `--dry-run` if mutating, exit codes), web descriptor (tier ladder, capability probe, fallback message, WebGPU-proof overclaim rejection) |
| `crates/rm-session/src/surface_docs.rs` | 489 | 5 | D26, D27, D28 | Docs descriptor (reference/guide/limitations/examples, versioned), tutorial descriptor (ordered runnable steps naming commands, outcome, language), template descriptor (typed variables, defaults, value resolution), existing catalog assets recorded |
| `crates/rm-session/src/surface_matrix.rs` | 383 | 5 | matrix | 1,600-cell builder, evidence-gated promotion, coverage report (by status/dimension/domain), gap list, deterministic digest, markdown rendering |
| Total | 2,873 | 32 | | plus this doc and `surfaces-guide.md` |

All modules self-contained (std + existing `serde`/`serde_json`
only), no I/O, no wall clock, deterministic. Each is
independently wireable; none imports a sibling, matching the
agent/security pack convention.

## Cell arithmetic

Workstream base = `2001 + domain_index*1000 + (index-1)*50`
(A=0 … H=7); cell RM = `base + dimension - 1`.
Examples: A01×D04 = RM-2004; C04×D08 = RM-4158 (materials
import/export); H20×D30 = RM-9980 (last surface cell).
`surface_catalog::cell_for_rm` reverse-maps and honestly returns
`None` for non-surface dimensions (D01, D25, …).

## Coverage (Phase A, model-only)

| Dimension | Cells | Evidence file |
| --- | ---: | --- |
| D04 command/session API | 160 | `surface_command.rs` |
| D05 RMScript API | 160 | `surface_script_editor.rs` |
| D06 editor surface | 160 | `surface_script_editor.rs` |
| D07 agent/MCP tool | 160 | `surface_command.rs` |
| D08 import/export | 160 | `surface_io.rs` |
| D26 documentation | 160 | `surface_docs.rs` |
| D27 tutorial/example | 160 | `surface_docs.rs` |
| D28 template/preset | 160 | `surface_docs.rs` |
| D29 CLI surface | 160 | `surface_io.rs` |
| D30 web runtime surface | 160 | `surface_io.rs` |
| **Total** | **1,600** | all `model_only`; verified-or-above **0** |

Per domain: 200 cells each (20 workstreams × 10 dimensions).

## What "model-only" does and does not claim, per dimension

- **D04** — Descriptor + invariants + a generated
  `<slug>_inspect`/`<slug>_apply` floor pair per workstream.
  Does *not* claim those commands exist in `COMMAND_REGISTRY`;
  `cross_check_registry` exists precisely to report the gap.
  Richer real commands (e.g. the existing asset/viewport/script
  families) supersede the floor pair in Phase B.
- **D05** — Module/signature/capability/example contract.
  Does not claim `studio.<slug>` modules exist in RMScript;
  example lint is textual (delimiters, declared-function call,
  forbidden host tokens), not compilation.
- **D06** — Placement/affordance/a11y/state contract with the
  no-UI-only-mutation rule. Does not claim any panel is built;
  editor pack (`pack*.ts`) and the live editor remain the
  implementation authority.
- **D07** — 1:1 MCP mirror derivation + schema shape matching
  `rm-mcp` (`x-schema-version: 1`, injected `session_id`,
  readOnly/destructive hints, `openWorldHint` forced false).
  Does not claim tools are listed by the server.
- **D08** — Format-row/loss/round-trip contract; floor rows are
  `project_ron` (lossless identity) + `json` (subset, named
  losses). Domain formats (glTF/USD/media) are Phase B rows
  grounded in the Wave 18 asset matrix, not claimed here.
- **D26** — Page-path/limitations/example contract. The pages
  themselves are not written by this pack (except this map and
  the guide); `docs/mega/product-*.md` remains the docs layer.
- **D27** — Runnable-step tutorial contract; floor tutorial is
  inspect → apply → verify/undo. Existing first-render
  tutorials (EN/BN) are recorded in `EXISTING_CATALOG_ASSETS`,
  not re-claimed.
- **D28** — Typed-variable template contract + value
  resolution; floor variables mirror the proven
  title/duration/aspect set. Existing templates
  (product-scene/social-clip/bangla-lesson) recorded, not
  re-claimed.
- **D29** — Subcommand/`--json`/`--dry-run`/exit-code contract
  against the clap tree in `rm-cli`. Generated
  `<slug-kebab> inspect|apply` paths are proposals; existing
  subcommands (render/export/script/rig/…) supersede them.
- **D30** — Tier/fallback/probe contract. Explicitly does not
  claim WebGPU proof (CI browser proof was WebGL2/SwiftShader);
  the validator rejects descriptors that claim it.

## Phase B wiring checklist (remaining work)

1. Add six `mod surface_*;` lines to `crates/rm-session/src/lib.rs`
   (existing-file edit, coordinator-owned), run CI, fix fallout.
2. Cross-checks against live surfaces: D04/D07 vs
   `COMMAND_REGISTRY` + `rm-mcp::tool_definitions`, D06 vs editor
   panels, D29 vs clap subcommand tree, D30 vs `rm-web`
   capability probe, D26 paths vs files on disk, D27 step
   commands executed as tests, D28 ids vs `templates/`.
3. Replace floor descriptors with real per-workstream surfaces
   where they exist; mark genuinely headless-only cells
   `not_applicable` with reasons (terminal, evidence required).
4. Promote cells gate-by-gate with evidence; only
   `ci_verified`+ may count in `PROGRAM_STATUS.md`.
5. Regenerate this coverage table from `coverage_report` /
   `render_coverage_markdown` instead of hand-editing counts.
