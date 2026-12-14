# Adoption Wave 5 — Domains A+B leftovers (RM-2001..4000)

Base: counted 5,348/10,000. Source pool: cells still zero
after `docs/mega/fix-a-audit.md` + `fix-b-audit.md` and
Adoption Waves 1+3 (`adopt-{a,b}-wave1.md`,
`adopt-{a,b}-wave3.md`) — Domain A 145, Domain B 168,
total 313. Implementation:
`crates/rm-session/src/adopt_ab_wave5.rs` (new file only;
coordinator wires — see below). Counting rule unchanged: a
cell counts only where the real subject/surface executes in
a CI test; distinct real subject per workstream or zero.
**Newly counted: 119 (A 58 + B 61). Still zero: 194
(A 87 + B 107).** Ledger 5,348 → 5,467 if CI is green on
the wired module (coordinator promotes;
`PROGRAM_STATUS.md` not edited here). No local build/test
was run (CI-only law; `rustfmt` is also absent on this VM,
so the coordinator formats before push) — unverified until
CI.

## Subjects (distinct, asserted by digest)

- Domain A: each workstream's real `agent_*` fixture via
  the `write_a_*` subject builders (artifact, validator
  verdict, weighted items with per-item digests).
- Domain B: each workstream's shipped RMScript subject
  (`adopt_b_surfaces::SUBJECTS`) executed through real
  `script_run` dispatch (dry-run) on the shipped
  spinning-cube example; exact output + collected edits
  pinned before any dimension engine runs.
- All 40 subject digests asserted distinct; units/quantity
  are real (A item count/total item bytes, B output leaves
  + edits / measured VM instructions).

## Counted: 119 cells

### D32 loopback worker dispatch — 40

A: RM-2032, RM-2082, RM-2132, RM-2182, RM-2232, RM-2282,
RM-2332, RM-2382, RM-2432, RM-2482, RM-2532, RM-2582,
RM-2632, RM-2682, RM-2732, RM-2782, RM-2832, RM-2882,
RM-2932, RM-2982.
B: RM-3032, RM-3082, RM-3132, RM-3182, RM-3232, RM-3282,
RM-3332, RM-3382, RM-3432, RM-3482, RM-3532, RM-3582,
RM-3632, RM-3682, RM-3732, RM-3782, RM-3832, RM-3882,
RM-3932, RM-3982.

Real loopback TCP (`127.0.0.1:0` ephemeral): coordinator
dispatches the workstream job kind, the worker thread
re-produces that workstream's subject server-side (A
fixture builder / B `script_run` dispatch) and returns
digest/units/quantity, asserted equal to the locally
produced subject. Non-loopback endpoints and peers are
refused (`validate_loopback`, Wave 4). Limit: same-host
loopback only — no remote transport, TLS, auth, or hosted
queue is claimed.

### D36 local telemetry consent — 40

A: RM-2036, RM-2086, RM-2136, RM-2186, RM-2236, RM-2286,
RM-2336, RM-2386, RM-2436, RM-2486, RM-2536, RM-2586,
RM-2636, RM-2686, RM-2736, RM-2786, RM-2836, RM-2886,
RM-2936, RM-2986.
B: RM-3036, RM-3086, RM-3136, RM-3186, RM-3236, RM-3286,
RM-3336, RM-3386, RM-3436, RM-3486, RM-3536, RM-3586,
RM-3636, RM-3686, RM-3736, RM-3786, RM-3836, RM-3886,
RM-3936, RM-3986.

Consent defaults off (Wave 4 `TelemetryConsent`): send is
refused before grant and after revoke, with no connection
made. Granted, one aggregate-only event per workstream
(distinct event name + units/quantity; no entries, digest,
content, or paths — asserted) is sent to a loopback
receiver and acked. Limit: local endpoint only; no hosted
telemetry service exists or is claimed.

### D42 glTF/USD/OBJ round-trip — 36

A: RM-2042, RM-2092, RM-2142, RM-2192, RM-2242, RM-2292,
RM-2342, RM-2442, RM-2492, RM-2542, RM-2592, RM-2642,
RM-2692, RM-2742, RM-2792, RM-2892, RM-2942, RM-2992
(A08 RM-2392 + A17 RM-2842 prior-counted, not re-claimed).
B: RM-3042, RM-3092, RM-3142, RM-3192, RM-3242, RM-3292,
RM-3392, RM-3442, RM-3492, RM-3542, RM-3592, RM-3642,
RM-3692, RM-3742, RM-3792, RM-3842, RM-3942, RM-3992
(B07 RM-3342 + B18 RM-3892 prior-counted, not re-claimed).

A scene derived from the subject (one node per entry, one
fan-triangulated mesh over the entries, material colour
from the subject digest; distinct geometry per workstream)
round-trips through the shipped writers/parsers: GLB and
glTF JSON (`write_glb`/`write_gltf_json` → `parse_gltf`,
GLB `verify_round_trip` verified), OBJ+MTL (`write_obj` →
`parse_obj`), USDA (`write_usda` → `parse_usda`, `#usda
1.0` header asserted). Triangles/meshes/materials asserted
per format; OBJ/USDA feature losses are reported by
`verify_round_trip_format` (`unsupported_dropped`), not
hidden. Limit: Blender execution is absent on the CI
runner and is not claimed.

### D14 capability boundary — 3 (Domain B)

RM-3414 (B09 reactive state), RM-3914 (B19 testing),
RM-3964 (B20 evolution): the h-b relabels zeroed in the
fix audit, now executed on the real boundary. Pure
subjects (B19/B20) run exact under a query-only grant;
write builtins are denied with typed `script_error` under
that grant (B09's own `set_anim_parameter` subject; a
write probe appended to the B19/B20 subjects), and the
same probe succeeds with the default grant, proving the
denial is the capability boundary, not syntax.

### Task dimensions with no remaining A/B zero cell

D02/D03/D10/D12/D22/D24/D25/D26/D45/D49 (both domains),
A D46, and B D41 have no zero cell left in A/B: they were
counted in prior phases, the fix phase, or Waves 1/3
(e.g. B D02/D03/D10 in Wave 1, A D46 + B D41 in Wave 3,
D12 measured software samples with provenance in the fix
phase). Nothing here recounts them; the partition test
asserts counted ∩ zeroed = ∅ over the 313-cell pool.

## Still zero: 194 cells, with reasons

- **D30 web x40** (A RM-2030..2980 step 50; B
  RM-3030..3980 step 50): web runtime needs the
  headless-Chrome player proof per workstream surface; no
  browser executes from `rm-session`. Next step: Chrome
  proof harness (adoption-map tranche a).
- **D47 release x40** (A RM-2047..2997 step 50; B
  RM-3047..3997 step 50): signing keys + tagged-release
  proof are the user's decision. Blocked-human/external.
- **D50 ownership x40** (A RM-2050..3000 step 50; B
  RM-3050..4000 step 50): named owner + support path +
  escalation per workstream; role strings count zero
  (fix-audit precedent). Blocked-human: the user names
  owners (or rules role-owner + runbook drill counts).
- **D17 x28** — A: RM-2117, RM-2267, RM-2317, RM-2367,
  RM-2467, RM-2517, RM-2567, RM-2767, RM-2817, RM-2867,
  RM-2917. B: RM-3067, RM-3167, RM-3217, RM-3267, RM-3317,
  RM-3367, RM-3417, RM-3467, RM-3517, RM-3567, RM-3617,
  RM-3667, RM-3717, RM-3767, RM-3817, RM-3917, RM-3967.
  No mounted EN/BN label surface for these workstreams
  (Wave 3 mounted A04/A14/A15/A20 only); screen-reader
  verdict is the user's and is not claimed anywhere here.
- **A D41 x11** — RM-2091, RM-2291, RM-2341, RM-2391,
  RM-2491, RM-2541, RM-2691, RM-2741, RM-2841, RM-2891,
  RM-2941: the only shipped runnable plugin is
  subtitle-lint; it has no genuine hook point for intent,
  grounding, scene/rig reasoning, coordination, memory,
  evaluation, observability, licensing, scheduling, or
  handoff (Wave 1 finding, unchanged). Next step: ship
  runnable plugins for those hook points.
- **D28 x9** — A: RM-2478, RM-2528, RM-2578, RM-2728.
  B: RM-3028, RM-3428, RM-3478, RM-3528, RM-3828. No
  shipped reusable template/preset content for these
  workstreams (coordination/memory/approval/observability;
  grammar/reactive/event/scheduler/profiler presets).
- **A D29 RM-2329**: no pack verb performs scene
  inspection; `rustmotion world` bypasses session dispatch
  (Wave 1 finding, unchanged).
- **B D46 x16** — RM-3046, RM-3146, RM-3196, RM-3246,
  RM-3296, RM-3346, RM-3396, RM-3446, RM-3496, RM-3546,
  RM-3596, RM-3696, RM-3746, RM-3796, RM-3846, RM-3946:
  no real deprecated RMScript API exists to warn on —
  RMS013 is a catalog entry only and the lint
  deprecated-name map ships empty (Wave 3 finding,
  unchanged). The session `preview_cancel` alias is Domain
  A's deprecation subject, not an RMScript API.
- **B D20 x6** — RM-3070, RM-3320, RM-3470, RM-3520,
  RM-3770, RM-3870: no old shipped fixture is tied to
  B02/B07/B10/B11/B16/B18; reusing another workstream's
  fixture would not be distinct (Wave 3 finding).
- **Coordinator-trimmed x3** — RM-3705, RM-3805 (B D05),
  RM-3779 (B D29): trimmed from the Wave 1 ledger
  (86 → 83); not re-claimed here.

Partition: counted 119 + zeroed 194 = 313 = A remaining
145 + B remaining 168, disjoint and exhaustive (asserted
in `counted_ids_partition_against_ab_zeroed_pool`). No
cell counted here was counted before: every id is from
the fix audits' zeroed lists minus Waves 1/3 counted ids.

## Wiring instructions for the coordinator

1. Add to `crates/rm-session/src/lib.rs` with the other
   adoption modules: `pub mod adopt_ab_wave5;`
2. `cargo fmt` the new file (absent on the writer VM).
3. No registry/Cargo change: this module adds no commands
   and uses only existing dependencies (`rm-core` assets,
   `sha2`, `serde_json`) and sibling modules
   (`adopt_b_surfaces`, `adopt_g_wave4`, `write_a_*`).
4. Unverified until CI runs
   `cargo test -p rm-session adopt_ab_wave5` (tests:
   `subjects_are_distinct_real_artifacts`,
   `d32_loopback_worker_dispatch_ab`,
   `d36_local_telemetry_consent_ab`,
   `d42_interchange_round_trips_ab`,
   `d14_b_capability_boundary`,
   `counted_ids_partition_against_ab_zeroed_pool`).
   D32/D36 tests bind ephemeral `127.0.0.1` ports and spawn
   worker/receiver threads, same as Wave 4 G.
