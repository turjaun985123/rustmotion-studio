# Phase C — RMScript builtins + Web registration (writer 3)

Branch `mega/c-scriptweb` off `origin/main` 8d75bbe
(1294/10000). **New files only, no existing file edited.**
Nothing is wired yet: coordinator declares the modules and
routes fallthrough in integration, then CI judges. No local
build/test/script was run (workspace law).

## What this slice does

Phase A/B left the script and web packs as pure-logic modules
beside the live surfaces. This slice is the registration
layer that makes them reachable:

- **RMScript (B01–B20, D05):** 69 pack builtins catalogued
  with module/signature/summary/capability and dispatched to
  the existing `pack_*` logic. All pure and deterministic
  (seeded randomness only), so no capability grant is needed
  and scene mutation still goes through the existing
  edit-collecting builtins + validated session path.
- **Web (F01–F20, D04/D30):** 25 read-only `pack_*` JSON
  bridge commands catalogued and dispatched beside the live
  runtime commands, response shape identical to
  `runtime::handle` (`{ok:true,...}` /
  `{ok:false,error:{code,message}}`), plus a TypeScript
  mirror catalog and typed request builders.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-script/src/builtin_pack_stdlib.rs` | 667 | 6 | B03 dispatch: math/vec3/easing/seeded random/noise/strings/collections/time/color/inventory (48 names) + shared arg helpers |
| `crates/rm-script/src/builtin_pack_scene.rs` | 577 | 5 | B01/B02/B04–B07/B12–B14/B18–B20 dispatch: ids, assets, curve sampling, state machines, IK, skin weights, diagnostics, sandbox/version checks (20 names) |
| `crates/rm-script/src/builtin_pack_registry.rs` | 283 | 5 | 69-entry catalog, unified dispatch, collision/dispatchability validation, generated markdown + completions |
| `crates/rm-web/src/register_pack_player.rs` | 390 | 5 | F05/F11/F16/F17/F18/F20 handlers: player transitions, captions, A/V sync, keys, contrast, XR decision, stream health/bitrate, PWA/offline |
| `crates/rm-web/src/register_pack_commands.rs` | 481 | 5 | 25-command catalog + F01/F02/F04/F07/F08/F09/F10/F19/F20 handlers, registry validation, JSON catalog |
| `web/src/register-pack-commands.ts` | 158 | — | TS catalog mirror, validation, strict request builder, response narrowing |
| `web/src/register-pack-player.ts` | 185 | — | Typed request builders (player/captions/XR/stream/PWA/probe) |
| `docs/mega/c-scriptweb-cells.md` | this file | — | mapping + integration recipe |

Totals: 7 code files, 2,741 lines, 26 Rust unit tests written
(unverified until integration CI), 69 script builtins,
25 web commands.

## Invariants (enforced in code + tests)

- Script: no pack name collides with `builtin_names()`, no
  duplicates, every catalog name dispatchable, signatures
  start with the function name, modules are `studio.*`.
- Web: every command `pack_`-prefixed, collides with neither
  live runtime commands (`capabilities`, `load_project`,
  `evaluate`, `set_parameter`, `get_state`, `hash_bytes`,
  `three_convert`, `dispose`) nor `pack_api::KNOWN_COMMANDS`,
  all read-only (`mutating: false`), every command
  dispatchable. TS builder rejects unknown commands/fields.
- Honesty: XR/stream/tier results are decision models from
  host-supplied probes — no WebGPU-pixel, device, codec, or
  transport claim is added by this slice.

## Cell mapping (registration evidence only, none closed here)

| Domain | Workstreams touched | Dimensions evidenced |
| --- | --- | --- |
| B RMScript | B01 B02 B03 B04 B05 B06 B07 B12 B13 B14 B18 B19 B20 | D05 script API (69 registered functions), D09 validation, D10 diagnostics surface, D14 capability declaration, D21 unit tests, D26 generated reference table |
| F Web | F01 F02 F04 F05 F07 F08 F09 F10 F11 F16 F17 F18 F19 F20 | D04 typed commands (25), D05/D30 web surface + TS mirror, D09/D10 typed refusals, D17 accessibility helpers, D21 unit tests |

Closure still needs integration wiring + CI green + the
proof artifacts already listed in `script-cells.md` /
`web-cells.md`; this slice claims **0 newly closed cells**.

## Integration recipe (coordinator)

1. `crates/rm-script/src/lib.rs`: declare
   `pub mod builtin_pack_registry; pub mod builtin_pack_scene;
   pub mod builtin_pack_stdlib;` — route `call_builtin`
   fallthrough (unknown name) to
   `builtin_pack_registry::dispatch_pack_builtin` before the
   Name error, extend `builtin_names()`/capability lookup
   from the catalog, and feed `catalog_completions` to
   analysis/LSP. Note `Value::Builtin(&'static str)` needs
   catalog names interned as `&'static str` (they already are).
2. `crates/rm-web/src/lib.rs`: declare
   `pub mod register_pack_commands; pub mod register_pack_player;`
   — route `WebRuntime::handle` fallthrough to
   `register_pack_commands::handle_pack_command` before the
   unknown-command refusal.
3. `web/package.json`: export the two TS modules (e.g.
   `./register-pack-commands`, `./register-pack-player`) and
   add a node:test file mirroring the Rust registry tests;
   CI currently runs only `web.test.mjs` explicitly.
4. Run CI, fix fallout, then promote cells per
   `surfaces-guide.md` (model_only → wired → ci_verified →
   closed) with the run as evidence.

## Remaining / blocked

- B08–B11, B15–B17 script surfaces (editor extensions,
  reactive graph, events, scheduler, VM perf, debugger,
  profiler) have pack logic but no builtin registration in
  this slice — host-stateful, needs session wiring decisions.
- F03/F06/F12–F15 web surfaces (WebGL2 fallback proof,
  browser editor UI, CSP enforcement, Three.js migration
  fixtures, framework adapters, real-time interaction) remain
  as listed in `web-cells.md`; registration here is
  decision-command only.
- Known pre-existing mismatch, untouched: `pack_api::
  KNOWN_COMMANDS` says `evaluate_frame`/`seek`/`play` while
  the live runtime dispatches `evaluate` and has no
  seek/play commands — coordinator to reconcile in
  integration (registry validation treats both lists as
  reserved either way).
- Hardware/browser proof unchanged: WebGPU pixels, XR
  device, mobile thermal, OPFS/IndexedDB, live transport,
  Vega 7 numbers all still owed.
