# Phase H writer 2 — Domain B real per-workstream proof (evidence)

Branch `mega/h-b` off main `84f89c2` (2,917/10,000). This
replaces the Phase G seeded-envelope basis for B01–B20
(counted zero: one generic model seeded with workstream
id/title/host command, golden hash of the seed, host command
resolved but never executed) with executed fixtures:
`crates/rm-script/src/proof_b_core.rs` (B01–B07),
`proof_b_runtime.rs` (B08–B13), `proof_b_tools.rs` (B14–B20),
partition/validator `proof_b_catalog.rs`. Cell list and
counting rules: `docs/mega/h-b-cells.md` (282 of 426 envelope
cells replaced, 144 not replaced, 10 prior-strengthened tags
never re-claimed). New files only, unwired; the integrator
declares the modules and CI judges. No local builds/tests
were run by the writer (workspace law).

## Fixture contract (every workstream)

1. A workstream-specific RMScript program executed on **both**
   engines — bytecode VM and reference interpreter — with
   identical output, edits and logs (`run_both`), using the
   real core/pack builtins for that workstream.
2. The workstream's actual `pack_*` API executed on concrete
   positive, negative and boundary inputs, including Bangla
   identifiers/text where localization is claimed.
3. A domain-specific malformed/property sweep (not a generic
   seeded envelope): malformed programs, types, assets,
   manifests, timers, locks, profiler misuse, semvers, …
4. Dimension-tagged checks (`Dxx ...`) in the returned
   `ProofReport`; `proof_b_catalog::validate` requires the
   tag set to equal replaced + prior-strengthened exactly,
   digests distinct across all 20 reports, and these docs to
   name every replaced RM cell. D12/D37 are deterministic
   instruction counts from the real run (not wall-clock);
   D13 is the measured heap estimate against a cap.

## Per-workstream fixtures

- **B01 Language grammar** (`proof_b01`): Bangla-identifier
  program with closure, for/while/if, record/list, optional
  chain, duration/angle literals and interpolation, golden
  output on both engines; grammar production inventory unique,
  precedence ordering, keyword/identifier rules; format →
  reparse → rerun round-trip; pure program under
  `Capabilities::none` with `add_scene` capability-denied;
  6 malformed programs rejected with spans.
- **B02 Type system** (`proof_b02`): `diagnostic_info` /
  identifier builtins in-script; annotation parse/display
  round-trip over 11 types incl. units/optionals/handles;
  `SceneSpec` interface reused by two record shapes (width
  subtyping, missing field rejected); unit algebra
  (frames+seconds rejected, s→ms exact, frames→s needs fps);
  diagnostic catalog codes unique, did-you-mean; malformed
  annotation/unit sweep.
- **B03 Standard library** (`proof_b03`): pack builtins
  (`remap`, `mod_euclid`, `wrap_degrees`, `easing_eval`,
  `char_count` on শিয়াল, timecode format/parse, `slugify`,
  `median_list`, `vec3_cross`) with golden output; every
  easing preset endpoint-exact and name-round-tripping;
  seeded `random_at` stream reproducible; repeat/range/chunk
  caps reject oversize; hex-color and timecode round-trips,
  black/white contrast 21:1; module inventory vs catalog
  signatures.
- **B04 Scene API** (`proof_b04`): real edit-collecting
  builtins build a forest scene (nodes, tag, move, Bangla
  dialogue ক্ষমা করো) — 6 edits, types in call order, edit
  JSON serialize/reparse round-trip; pack `SceneBuilder`
  rejects duplicate/dangling/zero-duration/unknown edits
  without changing its digest; id rules reject paths;
  write-grant gate; same scene under tightened limits.
- **B05 Animation API** (`proof_b05`): `curve_sample`
  (linear/step), `state_machine_tick`, `easing_eval`
  in-script; curve key sorting, duplicate/NaN key rejection,
  smooth sample with end holds, retime ×2, curve edit JSON
  export; looping/one-shot clips; event-track window with
  Bangla event লাফ; state-machine guards and unreachable
  state detection.
- **B06 Rigging API** (`proof_b06`): `two_bone_ik` 3-4-5
  golden angles and unreachable case, `skin_weight_problems`
  in-script; rig template hips→spine→মাথা with chain/length,
  duplicate/dangling/zero-length rejections; pose blend
  midpoint validates, stale pose (limit + unknown bone)
  reports both problems; pose JSON round-trip; degenerate
  IK and skin-weight sweeps.
- **B07 Asset API** (`proof_b07`): `asset_kind_for` /
  `asset_preflight` builtins in-script; asset template set
  (model + Bangla-id audio + font) with identity/hash/license
  preflight-clean; duplicate-id/shared-hash/missing-kind
  defects each named; extension→kind table; path traversal,
  bad hash and missing license rejected.
- **B08 UI and editor API** (`proof_b08`): extension data
  with Bangla title শিয়াল টুল in-script; manifest validation,
  semver version, effective grants = requested ∩ host,
  write command approval-gated and ungranted command denied,
  manifest JSON round-trip; malformed manifest (duplicate
  command, unrequested capability, empty title, spaced id)
  reports every problem. No live editor is claimed (D22/D31
  stay open).
- **B09 Reactive state** (`proof_b09`): derived-value script;
  reactive graph sources/derived (product/mean), dependents
  invalidation set, cycle/derived-set/unknown rejections;
  snapshot → mutate → diff → restore with version bumps;
  snapshot JSON round-trip.
- **B10 Event system** (`proof_b10`): event list with Bangla
  লাফ in-script; queue total order (frame, kind priority,
  seq) regardless of emission order, bounded drain, trace
  render + parse-back round-trip, deterministic replay,
  purge-by-owner, malformed emissions rejected; subscription
  exact-then-wildcard handlers.
- **B11 Deterministic scheduler** (`proof_b11`): tick script;
  timers fire in (due, seq) order incl. Bangla timer লাফ,
  repeating timer catches up without burst, time never runs
  backwards, cancel; scheduler state round-trip; fixed
  stepper spiral cap drops and reports backlog; cooperative
  task plan streams 100/100/50/0 units; malformed timers
  rejected.
- **B12 Sandbox and capabilities** (`proof_b12`):
  `capability_check` builtins (allowed/forbidden/unknown);
  forbidden capabilities (network/fs/process/env) never
  granted by value or name, intersection only narrows,
  missing capability named; grant-names round-trip; header
  directives narrow but cannot widen, module import needs
  the read grant; budget tracker exhaustion named per budget;
  runaway loop stopped by the real step budget.
- **B13 Package manager** (`proof_b13`): `semver_parse`
  builtins; caret/tilde/at-least requirements and highest
  satisfying selection; lockfile validation, capability
  union, upgrade diff and inverse rollback diff,
  same-version checksum-change alarm; signature record binds
  name+version+checksum; malformed lock (duplicate, short
  checksum, forbidden/unknown capability) reported; real
  `parse_manifest` / `checksum_source` / `version_satisfies`
  agree with the pack model.
- **B14 Compiler optimization** (`proof_b14`):
  `is_pure_builtin` boundary in-script; IR constant folding +
  algebraic simplification + branch pruning with stats,
  equivalence over sample environments, division-by-zero
  error preserved (never folded); dead-binding elimination
  keeps effectful bindings; CSE detection; cost estimate
  shrinks; real `compile` + `disassemble` bytecode export.
- **B15 VM performance** (`proof_b15`): profiled loop script
  (golden 1225) with deterministic instruction/function/
  builtin/peak-stack counts; profile JSON round-trip and
  markdown report; cost-model hot classes and budget-tier
  boundary; dispatch-cache hit rate and cold sites; tiny
  step budget stops the loop. No wall-clock or hardware
  timing is claimed.
- **B16 Debugger** (`proof_b16`): real `DebugSession` over
  the VM — breakpoint at line 3 with locals/call stack,
  read-only watch (write builtin denied), step-over,
  second breakpoint hit, finish with run; debug-state JSON
  export; pack breakpoint ignore-count/condition model,
  stepping depth rules, watch change diff, session phases,
  golden call-stack render; malformed debug inputs rejected.
- **B17 Profiler** (`proof_b17`): profiled script with Bangla
  function গরম; profile under `Capabilities::none`; pack
  profiler self/total attribution, hot line share, report,
  merge aggregation (50+10 instructions, line 30→40);
  exit-mismatch/empty-stack misuse rejected; profile
  backup/restore round-trip.
- **B18 Language server** (`proof_b18`): `lint_quick_fixes` /
  `format_source` builtins in-script; real analysis backend
  on a Bangla-identifier program — document symbols,
  unknown-function diagnostic with suggestion, hover,
  definition, references; completions filtered and
  rank-capped; UTF-16 position round-trips; outline golden;
  occurrences skip strings/comments; rename plan applied
  with keyword/existing-name gates; semantic tokens,
  formatter idempotence, lint rules incl. deprecated-name
  RMS-L06 with quick fix.
- **B19 Testing framework** (`proof_b19`): `assert_approx` /
  `compare_golden` builtins in-script (failure is a script
  error); assertion helpers and golden first-difference
  line; generated cases deterministic by seed, name/tag
  selection, runner aggregation (3 passed, 1 failed,
  1 skipped) with green gate; report JSON round-trip.
- **B20 Language evolution and compatibility** (`proof_b20`):
  `script_compatibility` / `edition_features` builtins;
  whole compatibility matrix golden (old-on-new compatible,
  new-on-old and cross-major breaking); edition-1 feature
  preset, unknown editions rejected; breaking change without
  migration note rejected, with Bangla migration note
  accepted; deprecation lifecycle active→deprecated→removed
  with replacement warning; malformed semver sweep;
  edition-1 script still executes.

## Honest limits

- 144 envelope cells are **not** replaced (per-workstream
  list in `h-b-cells.md`): no live editor/GPU host, no
  distributed dispatch (D32), telemetry transport (D36),
  DCC exchange (D42), tagged-release proof (D47), named
  ownership (D50), and no dimension behaviour the fixture
  does not actually execute.
- D12/D37 are instruction counts, D13 a heap estimate —
  hardware timing and real-GPU numbers remain the user's
  Vega 7 PC / CI samples and are not claimed.
- Fixtures are unwired until the integrator declares the
  modules; every claim above is pending CI green on the
  merged tree. One latent risk found while writing (not
  exercised, not claimed): `pack_scene::Curve::sample`
  with a NaN frame would underflow its key index — NaN
  keyframe values are rejected at `add_key`, but a NaN
  sample frame is not guarded.
