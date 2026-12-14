# Adoption Wave 3 — Domain B engines (RMScript RM-3001..4000)

Base: counted 4,123/10,000. Scope: the 189 cells zeroed in
`docs/mega/fix-b-audit.md` under D15/D18/D19/D33/D34/D35/
D38/D39/D40/D43/D44 (generic engines fed `bXX` template
strings) plus D41 plugin hooks, D45 API pin, D46
deprecation, D20 old-fixture migration and D27 tutorial
where genuine. Result: **167 counted, 22 still zero**
(pending coordinator wiring + CI green on the exact commit;
no local builds/tests were run, workspace law — `rustfmt`
only; nothing here is verified until CI).

Files (new only; coordinator wires):

| File | Cells |
| --- | --- |
| `crates/rm-script/src/adopt_b_wave3.rs` | all 167 |
| `docs/mega/adopt-b-wave3.md` | this doc + D27 tutorials |

Wiring (coordinator): add `pub mod adopt_b_wave3;` to
`crates/rm-script/src/lib.rs`. No Cargo changes, no shared
files edited. If all 167 promote: 4,123 + 167 = 4,290/10,000
before other domains' Wave 3.

Subject per workstream (distinct, asserted in every test by
digest): the workstream's executed `proof_bXX` fixture
report — its real RMScript program on both engines plus its
`pack_*` API checks (output, edits, instructions, heap,
dimension-tagged checks, digest) — plus a hook expression
calling that workstream's shipped builtin with exact
expected output. Every engine below is fed state derived
from that subject, never a `bXX` template string.

## Counted: 167

- **D15 audit/provenance x8** (RM-3015, 3065, 3115, 3215,
  3265, 3315, 3365, 3415): hash chain over the executed
  fixture's provenance events (identity/digest, output,
  edits, instructions/heap, checks); tampering detected.
- **D18 undo/recovery x13** (RM-3018, 3068, 3118, 3218,
  3268, 3318, 3368, 3518, 3668, 3818, 3868, 3918, 3968):
  journal over the subject's real execution stages
  (pre-run, output/edits, profiled digest), undo/redo
  round-trip, and recovery by replay — re-executing the
  fixture reproduces digest/output/edits exactly. Limit:
  in-process journal + replay, not session undo.
- **D19 collaboration/diff x3** (RM-3019, 3069, 3119):
  three-way merge over the subject state map; disjoint
  field edits merge, same-field divergence is a named
  conflict; `snapshot_diff` names the changed field.
- **D20 versioning/migration x3** (RM-3170 B04, RM-3270
  B06, RM-3920 B19): old shipped fixtures
  (`examples/scripts/fox-story.rms` Wave 7, `rig-fox.rms`
  Wave 13, `runtime-test.rms` Wave 8) migrated to the
  current runtime — diagnostics clean, compiles to
  bytecode v1, formatter idempotent, compatibility verdict
  `compatible`; runtime-test also executes as-is.
- **D27 tutorial x2** (RM-3377 B08, RM-3427 B09): the
  user-runnable tutorials below, extracted verbatim from
  this doc by the test and executed.
- **D33 cache/streaming x14** (RM-3033, 3083, 3183, 3233,
  3283, 3333, 3383, 3583, 3633, 3783, 3833, 3883, 3933,
  3983): bounded LRU keyed by the subject's real check
  lines with eviction + invalidation; compile cache keyed
  by `checksum_source` of the hook program (hit on same
  source, miss on edit).
- **D34 low-resource fallback x12** (RM-3034, 3084, 3134,
  3234, 3284, 3334, 3384, 3434, 3484, 3634, 3784, 3834):
  cpu-minimal plan with explicit loss; constrained run
  (step/heap caps derived from the measured full run,
  profiling off) preserves output/edits exactly; a starved
  run fails with typed `ErrorKind::Budget`, never a wrong
  output.
- **D35 quality tiers x20** (RM-3035..3985 step 50): the
  shipped `delivery_presets()` tiers preview/review/final/
  archival executed and pinned (widths, codec, container);
  each workstream subject evaluated against them
  (output/edits tier-invariant, cost = real instructions).
  Limit: tiers are the delivery surface, not a
  per-workstream render; coordinator may downgrade.
- **D38 approval gates x10** (RM-3038, 3088, 3138, 3238,
  3288, 3338, 3438, 3488, 3538, 3838): gate over the
  subject's real export action (edits + measured cost +
  digest) blocks unapproved, passes approved; write hooks
  under a withheld grant denied with typed Capability.
- **D39 backup/recovery x15** (RM-3039, 3089, 3139, 3189,
  3239, 3289, 3339, 3389, 3439, 3489, 3589, 3689, 3789,
  3889, 3989): snapshot/restore of the serialized proof
  report with corruption detection; restored state replays
  to the same digest.
- **D40 concurrency x13** (RM-3040, 3090, 3140, 3240, 3340,
  3390, 3590, 3690, 3740, 3790, 3840, 3940, 3990): CAS
  where the version token is the subject's real digest and
  values are its output/checks; stale writer rejected with
  value untouched, rebased writer commits. (The w-b engine
  took no input; this one is subject-keyed.)
- **D41 plugin boundary x17** (RM-3041, 3091, 3141, 3191,
  3241, 3291, 3341, 3441, 3491, 3541, 3691, 3741, 3791,
  3841, 3891, 3941, 3991): each workstream's builtin call
  wrapped as a hook in a host-provided RMScript module,
  imported and invoked through the real module runtime;
  a module declaring a withheld write grant is refused at
  import with typed Capability. Limit: script-module
  plugin hook, not the subprocess plugin host
  (`subtitle-lint` has no hook point in these workstreams);
  coordinator may downgrade.
- **D43 asset pipeline x17** (RM-3043, 3093, 3143, 3243,
  3293, 3393, 3443, 3493, 3543, 3593, 3693, 3743, 3793,
  3843, 3893, 3943, 3993): the subject's script artifact
  (hook program + proof report) through the real
  `asset_preflight`/`asset_kind_for` builtins under its
  content hash, pipeline identity/relink-by-id, edited
  artifact changes identity. Limit: script-artifact asset
  identity/preflight, no media pipeline claimed;
  coordinator may downgrade.
- **D44 data privacy x16** (RM-3044, 3094, 3144, 3194,
  3244, 3294, 3344, 3394, 3444, 3494, 3544, 3644, 3694,
  3744, 3944, 3994): redaction of the subject's real run
  record (source text, path, content hash removed;
  aggregate output/instructions kept, no source leak);
  minimized-grant run still exact.
- **D45 API compatibility x4** (RM-3395 B08, RM-3445 B09,
  RM-3495 B10, RM-3545 B11): pin of the real exported
  contract — builtin doc signature, capability, edit type
  from an executed run (`addNode`/`setAnimParameter`/
  `addAnimEvent`, timeline record), LANGUAGE/STDLIB 1.0,
  bytecode v1.

## Still zero: 22

- **D46 deprecation x16** (RM-3046, 3146, 3196, 3246, 3296,
  3346, 3396, 3446, 3496, 3546, 3596, 3696, 3746, 3796,
  3846, 3946): no real deprecated RMScript API exists to
  warn on — RMS013 is a catalog entry only,
  `script_runs_on` never returns `DeprecatedButWorking`,
  and the lint deprecated-name map ships empty. Inventing
  a `bXX_old` name per workstream is the exact w-b failure;
  these count only when a real API is deprecated with
  shipped warnings.
- **D20 x6** (RM-3070 B02, RM-3320 B07, RM-3470 B10,
  RM-3520 B11, RM-3770 B16, RM-3870 B18): no old shipped
  fixture is tied to these workstreams; reusing another
  workstream's fixture would not be distinct.

Partition: 167 counted + 22 zero = 189, disjoint and
exhaustive over the scoped fix-b zeroed cells (asserted in
`partition_counted_plus_zero_is_the_189_cell_scope`); no
cell overlaps the fix-b newly-counted 214, the 368
prior-counted, or Wave 1's 86 (disjoint dimension sets).

## Tutorials (D27, executed verbatim by the test)

Save either snippet to a `.rms` file and run it with
`rustmotion script run <file>.rms --dry-run` (edits are
collected, nothing is applied without a project + save).

### Tutorial: B08 editor API — panel node and extension record

```rmscript
add_node({name: "panel", kind: "group", tags: ["ui"]});
let ext = {id: "fox-tools", commands: ["inspect", "apply"]};
[ext.id, len(ext.commands)];
```

One `addNode` edit is collected; the output is
`["fox-tools", 2.0]`.

### Tutorial: B09 reactive state — animation parameters

```rmscript
set_anim_parameter({name: "speed", frame: 0, value: 1});
set_anim_parameter({name: "speed", frame: 30, value: 2});
"speed";
```

Two `setAnimParameter` edits are collected (frames 0 and
30); the output is `"speed"`.
