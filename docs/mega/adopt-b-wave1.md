# Adoption Wave 1 — Domain B surfaces (RMScript RM-3001..4000)

Base: main `86bc77d`, counted 3,816/10,000. Scope: the
surface cells zeroed in `docs/mega/fix-b-audit.md` —
D04 x18, D07 x20, D29 x20, D05 x6, D02 x5, D03 x3,
D10 x14 = **86 cells**. All 86 are adopted below; none is
left zero. Unverified until coordinator wiring + CI green
(no local builds/tests, workspace law; `rustfmt` only).

## Files (new only; coordinator wires)

| File | Cells | Why there |
| --- | --- | --- |
| `crates/rm-script/src/adopt_b_surfaces.rs` | D05 x6, D02 x5, D03 x3, D10 x14 | rm-script owns builtins/schemas/errors |
| `crates/rm-session/src/adopt_b_surfaces.rs` | D04 x18 + shared `SUBJECTS` | real `SessionManager::dispatch`; rm-script cannot depend on rm-session (cycle) |
| `crates/rm-mcp/src/adopt_b_surfaces.rs` | D07 x20 | real MCP `tools/call` dispatch needs rm-mcp |
| `crates/rm-cli/src/adopt_b_surfaces.rs` | D29 x20 | shipped `rustmotion script` verbs are binary-crate code (`script_cmd::cmd_script`); rm-script cannot import them |

Wiring (coordinator): add `pub mod adopt_b_surfaces;` to
`crates/rm-script/src/lib.rs`, `crates/rm-session/src/lib.rs`,
`crates/rm-mcp/src/lib.rs`, and `mod adopt_b_surfaces;` to
`crates/rm-cli/src/main.rs`. No Cargo changes: rm-mcp and
rm-cli already depend on rm-session (shared subjects) and
rm-script. No shared files edited by this writer.

Subjects: one per workstream in
`rm_session::adopt_b_surfaces::SUBJECTS` — mostly the
workstream's proven `proof_b_*` program (exact expected
output + collected-edit count), so D04/D07/D29 execute the
same genuine subject on three real surfaces. Reused
commands/tools/verbs differ in subject, arguments/flags,
and assertion per workstream (tables below).

## Partition vs fix-b audit

Verified mechanically: the 86 RM ids are unique, every one
is in the fix-b w-b zeroed list (324), and none overlaps
the fix-b newly-counted 214 or (by that audit's partition)
the 368 prior-counted. B04/B16 D04 (RM-3154/RM-3754) were
prior-counted and are not re-claimed; B04/B16 appear only
in D07/D29 where they were zeroed. If all 86 promote:
3,816 + 86 = 3,902/10,000 before other domains' waves.

## D04 command/session API — 18 counted

Real registry commands via `SessionManager::dispatch`
(registry row asserted to exist — the w-b failure was
invented `script_run_bXX` names), project
`projects/examples/spinning-cube` open, dry-run collection
where edits are produced, typed output/edit assertions.

| Cell | WS | Command | Distinguishing args/assertion |
| --- | --- | --- | --- |
| RM-3004 | B01 grammar | `script_run` | grammar subject, engine=vm |
| RM-3054 | B02 types | `script_run` | engine=interpreter, type_of output |
| RM-3104 | B03 stdlib | `script_run` | max_steps budget, usage.instructions > 0 |
| RM-3204 | B05 animation | `script_run` | curve/state-machine subject |
| RM-3254 | B06 rigging | `script_run` | capabilities=[read,query] pure run |
| RM-3304 | B07 assets | `script_pack_builtins_inspect` + `script_run` | filter=asset names asset_kind_for/preflight/report |
| RM-3354 | B08 editor | `script_run` | panel node edit collected (1) |
| RM-3404 | B09 reactive | `script_run` | setAnimParameter edit collected (1) |
| RM-3454 | B10 events | `script_run` | addAnimEvent edit collected (1) |
| RM-3504 | B11 scheduler | `script_run` | deadline_ms, tick/time subject |
| RM-3554 | B12 sandbox | `script_pack_sandbox_apply` + `script_run` | grant plan write_capable=false; query-only write denied script_error |
| RM-3604 | B13 packages | `script_run` | modules map import -> 42; semver subject |
| RM-3654 | B14 compiler | `script_compile` | bytecode_version=1, disassembly header |
| RM-3704 | B15 VM | `script_run` | profile=true, profile/usage instructions > 0 |
| RM-3804 | B17 profiler | `script_run` | profile.functions["গরম"] > 0 |
| RM-3854 | B18 LSP | `script_diagnostics` | symbols greet; rmscript.unknown-function |
| RM-3904 | B19 testing | `script_run` | assert subject; failing assert script_error "boom" |
| RM-3954 | B20 evolution | `script_reload` | compat subject, reload.mode=initial |

## D07 agent/MCP tool — 20 counted

Same mapping as D04 plus B04/B16, executed through
JSON-RPC `tools/call` on `McpServer`; each tool asserted
present in `tools/list`, result asserted `isError=false`
with text content + structuredContent output/edits.
RM-3157 B04 `script_run` collects 6 scene edits.
RM-3757 B16 debugger tools end-to-end:
`script_debug_start` (breakpoint line 3, paused) ->
`script_debug_step` continue (line 3) ->
`script_debug_watch` n+1=1 -> `script_debug_state` ->
continue to finished (output 0.0) -> `script_debug_stop`.
Cells: RM-3007, 3057, 3107, 3157, 3207, 3257, 3307, 3357,
3407, 3457, 3507, 3557, 3607, 3657, 3707, 3757, 3807,
3857, 3907, 3957.

## D29 CLI surface — 20 counted

Real shipped verbs via `script_cmd::cmd_script` in-process
on subject files in a temp dir; Ok/Err + exit-code class
asserted, file side effects where the verb has them.
Limit: stdin-driven verbs (`debug`, `repl`, `lsp`) are not
executed in-process (would block on test stdin); B16 uses
check+lint on the debugger subject instead.

| Cell | WS | Verb(s) | Assertion |
| --- | --- | --- | --- |
| RM-3029 | B01 | fmt --write, check | indentation normalized in file |
| RM-3079 | B02 | check | type subject ok; truncated vec3 err code 2 |
| RM-3129 | B03 | doc | reference generated; missing file err code 4 |
| RM-3179 | B04 | run --dry-run | 6 scene edits collected (null host) |
| RM-3229 | B05 | run --engine interpreter | animation subject ok |
| RM-3279 | B06 | lint | rig builtins clean; unknown call err |
| RM-3329 | B07 | run --capabilities read,query | asset subject ok |
| RM-3379 | B08 | run --dry-run | panel edit subject ok |
| RM-3429 | B09 | run --dry-run | reactive parameter subject ok |
| RM-3479 | B10 | run --dry-run | event subject ok |
| RM-3529 | B11 | run --max-steps | scheduler subject ok |
| RM-3579 | B12 | run --capabilities query | sandbox ok; write builtin refused |
| RM-3629 | B13 | package check, run --package | real manifest+entry package executes |
| RM-3679 | B14 | check, lint | purity subject ok |
| RM-3729 | B15 | profile --json | VM loop profiled |
| RM-3779 | B16 | check, lint | debugger subject (see limit above) |
| RM-3829 | B17 | profile | markdown profile, Bangla fn subject |
| RM-3879 | B18 | lint, doc | LSP subject ok |
| RM-3929 | B19 | test | assert file passes; broken assert err |
| RM-3979 | B20 | check, run | compatibility subject ok |

## D05 RMScript API — 6 counted

Each workstream's real builtins named, registered-name +
capability asserted, executed on the VM with exact
output/edit/log/profile assertions. Limit: B15/B17 have
no pack builtin registered to them (Phase C catalog);
their adoption executes the core builtins those surfaces
exist to run/attribute (seeded random/noise1 under VM
profile counts; range attributed in profile.builtins +
গরম in profile.functions). Coordinator may downgrade
RM-3705/RM-3805 if that precedent is held stricter.

- RM-3405 B09 `set_anim_parameter` (write): two parameter
  keys -> two setAnimParameter edits.
- RM-3455 B10 `anim_event` (write): two events ->
  addAnimEvent edits, Bangla event name preserved.
- RM-3505 B11 `at`/`over`/`frames`/`seconds_of`: exact
  timeline arithmetic output.
- RM-3705 B15 `random`/`noise1`: deterministic, profile
  builtin counts random=2, noise1=1.
- RM-3755 B16 `log`/`assert`/`type_of`: log captured,
  type names exact.
- RM-3805 B17 `range` under profiler: builtin + function
  + line attribution asserted.

## D02 schema x5, D03 identity x3, D10 errors x14

D02 (shipped types produced by real runs, fields pinned):
RM-3652 B14 `Chunk` (name/params/spans/code/functions,
bytecode v1, disassembly header); RM-3702 B15 `ScriptRun`
JSON key set, profile only when requested; RM-3802 B17
`Profile` serde round-trip + key set + markdown;
RM-3852 B18 `Diagnostic`/`Symbol`/`Completion` JSON key
sets from real analysis; RM-3902 B19 `TestCase`/
`TestReport` executed over real script cases
(1 passed/1 failed summary).

D03 (shipped identity rules): RM-3653 B14 builtin names
unique + definition/references resolve `hot` (decl + 2
calls); RM-3703 B15 `checksum_source` deterministic,
content-sensitive, 64-char lowercase hex + chunk identity;
RM-3803 B17 profile identities (function/builtin/line
names) deterministic across reruns, wall_ms excluded.

D10 (real errors triggered, typed `ErrorKind` + stable
catalog/`rmscript.*` code pinned; invented `RMS-BUDGET`
replaced by `ErrorKind::Budget` + RMS009):
RM-3110 B03 Type/RMS005, RM-3210 B05 Arity/RMS004,
RM-3260 B06 Type/RMS016, RM-3360 B08 Type missing name,
RM-3410 B09 Type missing name, RM-3460 B10 Type missing
name, RM-3510 B11 Runtime fps-0/RMS006, RM-3610 B13
Name unknown-module/RMS003 + manifest validator,
RM-3660 B14 Parse/rmscript.parse/RMS001, RM-3710 B15
Budget/RMS009, RM-3760 B16 debug watch error +
rmscript.unknown-function, RM-3810 B17 profiled Budget,
RM-3910 B19 assert_approx Runtime + compare_golden
problems, RM-3960 B20 RMS-L06 deprecated lint + RMS013.
RMS008 capability-denied catalog pin included (denial
itself executed in D04/D07 B12).

## Zeroed in scope

None. All 86 scoped cells have a genuine executed surface
above. Stated limits that could justify coordinator
downgrade (not hidden): RM-3705/RM-3805 D05 (no
workstream-registered pack builtin; core builtins under
VM/profile attribution) and RM-3779 D29 (check+lint on
the debugger subject; stdin `debug` verb not executed
in-process). Everything else executes the named real
command/tool/verb/builtin/schema/error directly.
