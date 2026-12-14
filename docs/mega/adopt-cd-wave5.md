# Adoption Wave 5, Domains C+D — leftovers (213 counted, 2 zero)

Base: counted 5,348/10,000 (Wave 3 ledger; Wave 4 E–H
pending its own ledger). Assigned scope: the remaining
CI-closable C/D cells in D02/D03/D10/D22/D24/D25/D26/
D32/D36/D42, D12 bench-report shape, and D41/D45/D46/D49
leftovers. Nothing here counts until the coordinator
wires the module and CI is green on the exact commit;
partition is asserted in code
(`partition_exact_distinct_and_no_recount`).

## Adjudication: most assigned dimensions have nothing left

- D02/D03/D10/D26 counted Phase E, D25 Phase F,
  D22/D24/D49 Phase G (D24's two Domain D cells Phase B),
  D45 both domains Wave 3 — all 20 workstreams each.
  Recounting them would inflate the ledger. They are
  asserted disjoint from this wave's counted set; D45's
  Wave 3 pins are re-executed against the live registry
  as strengthening evidence only, not counted.
- Genuinely remaining pool: 215 cells — C D12 x16
  (trimmed from the Wave 3 ledger: no archived bench
  report) + C19/C20 D12 hardware, D32 x40, D36 x40,
  D41 x38 (C18, D-WS8 counted Wave 3), D42 x39 (D-WS6
  prior-counted), D46 x40.
- **213 counted, 2 zero** (below). If promoted after CI
  green: 5,348 + 213 = 5,561/10,000 before Wave 4's
  ledger is applied.

## Files (new only)

- `crates/rm-session/src/adopt_cd_wave5.rs` — subjects,
  scope/count partition, D32/D36/D42/D41/D46/D12 engines,
  tests.
- This doc.

Subjects are the Wave 1/3 real subjects rebuilt in-file:
Domain C from `adopt_c_surfaces::SURFACE_CASES` (distinct
registry command per workstream on a shipped example,
typed check asserted), Domain D from
`adopt_d_wave3::SPECS` read commands on the seeded
fox-dialogue rig/anim/sim subject. Command and subject
SHA-256 are asserted distinct per workstream within each
domain; every engine operates on the subject's flattened
real entries.

## Counted: 213 cells

- **D32 distributed worker x40** — real loopback worker
  dispatch: a worker thread bound to `127.0.0.1:0`
  receives the subject job over TCP, recomputes hash /
  entry count / byte length from the canonical state, and
  the client verifies the result (tampered result
  rejected in-test). Remote/TLS transport stays
  blocked-external.
  - C: RM-4032, RM-4082, RM-4132, RM-4182, RM-4232,
    RM-4282, RM-4332, RM-4382, RM-4432, RM-4482, RM-4532,
    RM-4582, RM-4632, RM-4682, RM-4732, RM-4782, RM-4832,
    RM-4882, RM-4932, RM-4982.
  - D: RM-5032, RM-5082, RM-5132, RM-5182, RM-5232,
    RM-5282, RM-5332, RM-5382, RM-5432, RM-5482, RM-5532,
    RM-5582, RM-5632, RM-5682, RM-5732, RM-5782, RM-5832,
    RM-5882, RM-5932, RM-5982.
- **D36 opt-in telemetry x40** — consent defaults off
  (sender refuses, no file created); after opt-in an
  allowlisted content-free event (domain/workstream/
  command/counts/hash prefix/consent version only, exact
  key set asserted) is appended to a local file;
  revocation refuses again. No hosted telemetry service
  is claimed.
  - C: RM-4036, RM-4086, RM-4136, RM-4186, RM-4236,
    RM-4286, RM-4336, RM-4386, RM-4436, RM-4486, RM-4536,
    RM-4586, RM-4636, RM-4686, RM-4736, RM-4786, RM-4836,
    RM-4886, RM-4936, RM-4986.
  - D: RM-5036, RM-5086, RM-5136, RM-5186, RM-5236,
    RM-5286, RM-5336, RM-5386, RM-5436, RM-5486, RM-5536,
    RM-5586, RM-5636, RM-5686, RM-5736, RM-5786, RM-5836,
    RM-5886, RM-5936, RM-5986.
- **D41 plugin boundary x38** — subject-inspector plugin
  (source ships in the module:
  `SUBJECT_INSPECTOR_PY` + `install_subject_inspector`)
  installed into a temp workspace and executed through
  the real `plugin_run` subprocess host per workstream:
  verifies the subject canonical hash in-plugin, calls
  allowlisted `scene_summary` back through the capability
  gate, and its `comment_add` write attempt is denied
  `capability_denied` (declares only `read`). Limit: the
  plugin ships as source in this module, not yet as a
  repo `plugins/` directory — a shared-tree addition for
  the coordinator; if that bar is held, these 38 move
  back to zero.
  - C: RM-4041, RM-4091, RM-4141, RM-4191, RM-4241,
    RM-4291, RM-4341, RM-4391, RM-4441, RM-4491, RM-4541,
    RM-4591, RM-4641, RM-4691, RM-4741, RM-4791, RM-4841,
    RM-4941, RM-4991.
  - D: RM-5041, RM-5091, RM-5141, RM-5191, RM-5241,
    RM-5291, RM-5341, RM-5441, RM-5491, RM-5541, RM-5591,
    RM-5641, RM-5691, RM-5741, RM-5791, RM-5841, RM-5891,
    RM-5941, RM-5991.
- **D42 interop/DCC x39** — each workstream's project
  scene (nearest shipped example for C03/C12/C13/C15/C19)
  converted with `project_to_interchange`, bound to the
  subject by scene name/metadata plus a named marker
  triangle node (placement encodes workstream/entry
  count, so bytes stay distinct where a format drops
  metadata), exported to glb/obj/
  usda in rotation with the shipped writers, reimported
  with the shipped parsers, checked with
  `verify_round_trip_format`: triangles survive exactly,
  every other difference is a named loss in the report.
  Export bytes are asserted distinct per workstream.
  Blender execution stays blocked (absent on runner).
  - C: RM-4042, RM-4092, RM-4142, RM-4192, RM-4242,
    RM-4292, RM-4342, RM-4392, RM-4442, RM-4492, RM-4542,
    RM-4592, RM-4642, RM-4692, RM-4742, RM-4792, RM-4842,
    RM-4892, RM-4942, RM-4992.
  - D: RM-5042, RM-5092, RM-5142, RM-5192, RM-5242,
    RM-5342, RM-5392, RM-5442, RM-5492, RM-5542, RM-5592,
    RM-5642, RM-5692, RM-5742, RM-5792, RM-5842, RM-5892,
    RM-5942, RM-5992.
- **D46 deprecation x40** — the genuinely legacy
  `preview_cancel` alias (registry: "Alias of job_cancel
  for preview jobs"), deprecated in Wave 3 Domain A,
  executed per workstream on its distinct subject
  preview job through `dispatch_deprecated`: warning
  names replacement + 0.3.0 removal window, alias still
  routes (`not_found`), replacement identical with no
  warning. Same precedent as A x19 and E x20.
  - C: RM-4046, RM-4096, RM-4146, RM-4196, RM-4246,
    RM-4296, RM-4346, RM-4396, RM-4446, RM-4496, RM-4546,
    RM-4596, RM-4646, RM-4696, RM-4746, RM-4796, RM-4846,
    RM-4896, RM-4946, RM-4996.
  - D: RM-5046, RM-5096, RM-5146, RM-5196, RM-5246,
    RM-5296, RM-5346, RM-5396, RM-5446, RM-5496, RM-5546,
    RM-5596, RM-5646, RM-5696, RM-5746, RM-5796, RM-5846,
    RM-5896, RM-5946, RM-5996.
- **D12 performance x16 (C only)** — measured CPU
  samples (5 warmup, 60 samples) of subject-state
  processing (canonicalize + hash + diff), bench-report
  shape with provenance (`software cpu=<RM_BENCH_CPU>
  commit=<GITHUB_SHA> workload=subject-state:<command>
  project=<example> budget=generous-software-ceiling`),
  Pass asserted against a generous 100 ms software
  ceiling. This is deliberately not the catalog frame
  budget and never a GPU/render-frame number; the report
  line (`adopt-cd-wave5-bench …`) is printed for the CI
  archive. Domain D D12 has no remaining cell (x12
  counted Wave 3, rest prior).
  - C: RM-4012, RM-4062, RM-4112, RM-4162, RM-4212,
    RM-4262, RM-4312, RM-4362, RM-4512, RM-4562, RM-4612,
    RM-4662, RM-4712, RM-4762, RM-4812, RM-4862.

## Zero: 2 cells

- RM-4912 (C19 D12) and RM-4962 (C20 D12) —
  blocked-human hardware legs (Vega 7 / real browsers);
  software samples are not substituted.

## Wiring (coordinator)

1. `crates/rm-session/src/lib.rs`: `pub mod
   adopt_cd_wave5;` with the other `adopt_*` modules.
   No Cargo.toml/Cargo.lock change (rm-core, serde_json
   already dependencies).
2. CI: `cargo fmt --all --check`, `cargo clippy
   --workspace --all-targets --locked -- -D warnings`,
   `cargo test --workspace --locked`. D41 spawns
   `python3` (same as existing plugin tests); D32 binds
   loopback TCP on an ephemeral port; D36/D41 temp
   workspaces are under the OS temp dir and removed.
3. Optional D12 archive leg: set `RM_BENCH_CPU` from
   `/proc/cpuinfo` and run the bench test with
   `--nocapture` to archive `adopt-cd-wave5-bench`
   lines with real provenance; Pass is already asserted
   in-test against the generous ceiling.
4. No local builds/tests were run by this writer
   (CI-only law); all counting is conditional on green
   CI on the exact commit.

## Honest limits

- D32 is loopback dispatch on one machine, not a remote
  worker fleet; D36 is a local file sender under consent,
  not a hosted telemetry service; D42 is glb/obj/usda
  file exchange through the shipped writers/parsers, not
  Blender/DCC-application execution.
- D41's plugin source ships in the Rust module and is
  installed by the test; it is not yet a repo `plugins/`
  directory (flagged above with its counting risk).
- D46's warning is emitted by the Wave 3 module entry
  point; the raw dispatch path does not warn yet (same
  limit as Domains A/E).
- D12 numbers are CPU subject-state processing labelled
  software against a generous ceiling, not frame/GPU
  performance. No visual-quality claim anywhere here.
