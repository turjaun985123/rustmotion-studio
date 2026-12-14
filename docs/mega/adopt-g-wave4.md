# Adoption Wave 4, Domain G — template-fed engines fed real production state (360 of 398)

Scope: the 398 cells assigned to this wave from the
zeroed pool in `docs/mega/fix-g-audit.md` — template-fed
engines D08/D13/D14/D15/D16/D17/D18/D19/D31/D33/D35/
D37/D38/D39/D40/D43/D44/D48/D49, D32 loopback worker
dispatch, D36 local telemetry consent/transport, and
D20/D27/D46 — each only for workstreams whose cell was
not prior-claimed in either `write_g_catalog` claimed
set. D01/D34 (fix phase) and D04–D07/D28/D29/D41
(Wave 2 surfaces) are outside this scope and are never
recounted. Counted 4,516/10,000 at wave start.
**Nothing here counts until the coordinator wires the
file and CI is green on the merged commit**; this doc
is the exact claim to promote then. Partition is
asserted in code (`partition_is_exact_and_surfaces_
distinct`): 360 counted + 38 zeroed = 398, disjoint
and exhaustive. No local build/test was run (standing
law); `rustfmt` is not installed on this VM, so the
coordinator's `cargo fmt` gate is part of verification.

## Files

- `crates/rm-session/src/adopt_g_wave4.rs` — subject
  specs (`SPECS`), scope/count partition (`SCOPE`,
  `COUNTED_DIMENSIONS`, `ZEROED_REASONS`), the dimension
  engines over real artifacts, loopback worker dispatch
  (D32), local telemetry consent/transport (D36), and
  execution tests. Placement: `rm-session` reaches the
  session registry/dispatch, capability gate, Wave 2
  `SURFACE_CASES`, and `bind3_pack_job_adoption`
  migration; it does not depend on `rm-distributed`, so
  the loopback transport is std TCP in-file with the
  same loopback-only law. No other file was edited.
- This doc (including the D27 tutorial below).

## Subject and execution shape

Real production state, distinct per workstream: the
Wave 2 surface commands executed through
`SessionManager::dispatch` on the shipped
`projects/examples/fox-dialogue` and
`projects/examples/spinning-cube` — G01 asset import
plan (staged file + sha256), G02 interchange matrix,
G03 project validation, G04 fox-vs-cube diff, G05
review report, G06 queue aging, G07 a real preview job
observed via `job_status`, G08 distributed schedule
chunks tiling 300 frames, G09 a real asset-pack archive
with hash manifest, G10 plan cost budget, G11
tenant-scoped job + dedupe key, G12 secret redaction,
G13 live `job_events` from a preview job, G14 verified
unpack of the G09 archive, G15 finishing preflight,
G16 caption QA over real dialogue cues, G17 delivery
rendition ladder, G18 license credits, G19 pipeline
DAG topological levels (`pipeline_dag_inspect`), G20
proof-claim evidence. Units/quantity are read from
typed fields of each result (staged files, matrix rows,
changed entities, priority points, chunks/covered
frames, packaged files/bytes, plan tasks/cost, cues/
max CPS, renditions/loudness, DAG nodes/levels, …).
Subject kinds, read commands, write commands, formats,
tier plans, tutorials and telemetry events are distinct
per workstream (asserted; every command checked against
`COMMAND_REGISTRY`, every write command capability-
gated Write/Export). Volatile fields (job ids,
timestamps, elapsed, scratch paths, job lifecycle
status/stage/message, progress sequence) are normalized
out so re-execution is digest-stable; G13 keeps only
the deterministic `job_started` event.

Engines operate on those artifacts, never an invented
field map:

- D08: export into the workstream's named interchange
  envelope with its named loss, import back digest-
  equal; foreign format refused.
- D13: measured canonical payload bytes + units ×
  native per-unit bytes, cap enforced (over-cap
  refused). D16: per-kind metric snapshot
  (units/quantity/bytes), names distinct.
- D14: live capability gate — a read-only host refuses
  each workstream's distinct write command with
  `capability_denied` (valid args, so the refusal is
  the gate).
- D15 (G07/G10 only, the unclaimed cells): provenance
  hash chain bound to the artifact digest;
  reorder/tamper detected.
- D18: payload edit + inverse restores digest-equal
  state. D19: field diff + three-way merge over real
  payloads, conflicting edits refused.
- D20: a real legacy pack-job row (bare-string
  `"queued"` status, dedupe key = artifact digest,
  kind = workstream kind) migrated through the shipped
  `bind3_pack_job_adoption::migrate_job_row`;
  substituted and future-shape rows refused.
- D27: the tutorial below, executed step by step in CI.
- D31: native subject path re-executed on freshly
  created managers, digest- and unit-equal.
- D32: real loopback worker dispatch per job kind —
  coordinator sends `{ws, kind, command}` over TCP to
  `127.0.0.1` (ephemeral port), the worker thread
  executes that workstream's real session command
  (including packing/unpacking and the G13 preview job)
  and returns the artifact manifest (units, quantity,
  digest, acceptance); coordinator verifies kind and
  manifest equality. Non-loopback targets and port 0
  are refused before connecting. **Same-host loopback
  only: no remote transport, TLS, auth, or hosted
  queue is claimed.**
- D33: bounded content-addressed artifact cache; hit
  serves the real artifact, per-workstream prefix
  invalidation, over-cap refused.
- D35: authored tier plan distinct per workstream
  (named tiers + named loss), bound to a shipped
  finishing profile read live via `finish_profiles`
  (codec/container asserted from the profile row).
  No tier pixels are judged.
- D36: local telemetry — consent defaults to
  not-asked/off, grant enables, revoke stops; the
  event carries only event name + aggregate
  units/quantity (no payload/content/paths) and is
  sent over loopback TCP to a caller-supplied local
  endpoint that acks it. Send without consent and
  send to a non-loopback address are both refused.
  **No hosted telemetry service exists or is claimed.**
- D37: cost = measured units × per-unit coefficient,
  cap enforced. D38: approval gate scaled by the
  artifact's real unit count and the write command's
  shipped approval class (destructive/expensive/
  final-delivery always gated).
- D39: checksummed snapshot/restore, corruption
  refused. D40: revision-checked store, stale writer
  refused.
- D43: asset relink scoring by content digest + name
  (exact digest relinks, name-only impostor scores
  0.5). D44: sensitive-key redaction + retention
  expiry.
- D48: acceptance over real state — units present,
  finite quantity, export/import round-trip digest-
  equal. D49: proof bundle binding kind/command/
  units/digest/acceptance under a checksum; tampering
  fails verification.

## D27 tutorial (user-runnable, executed in CI)

Open the shipped examples and run each step through
the session/MCP/CLI surface; check the typed result:

1. G01 `asset_import_plan` — stage the fox badge asset.
2. G02 `asset_matrix` — DCC rows incl. typed-unsupported.
3. G03 `project_validate` — fox project format valid.
4. G04 `project_diff` — fox-dialogue vs spinning-cube.
5. G05 `review_report` — open items and approvals.
6. G06 `pipeline_queue_inspect` — queue aging points.
7. G07 `preview_start` + `job_status` — worker job state.
8. G08 `production_schedule_inspect` — chunk tiling.
9. G09 `asset_pack` — hashed artifact package.
10. G10 `agent_plan_inspect` — plan cost vs budget.
11. G11 `pipeline_job_inspect` — tenant job + dedupe key.
12. G12 `security_redact_inspect` — secret shape redacted.
13. G13 `preview_start` + `job_events` — live job events.
14. G14 `asset_unpack` — verified package restore.
15. G15 `finish_preflight` — preview preset preflight.
16. G16 `finish_caption_qa` — dialogue cue reading speed.
17. G17 `production_delivery_inspect` — rendition ladder.
18. G18 `asset_credits` — credits grouped by license.
19. G19 `pipeline_dag_inspect` — DAG topological levels.
20. G20 `proof_claim_inspect` — missing acceptance evidence.

## Counted: 360 cells

- D08 import/export ×17: RM-8108, RM-8158, RM-8208,
  RM-8258, RM-8308, RM-8358, RM-8408, RM-8458, RM-8508,
  RM-8558, RM-8608, RM-8658, RM-8708, RM-8808, RM-8858,
  RM-8908, RM-8958.
- D13 memory budget ×17: RM-8063, RM-8113, RM-8163,
  RM-8213, RM-8263, RM-8363, RM-8463, RM-8513, RM-8563,
  RM-8613, RM-8663, RM-8713, RM-8763, RM-8813, RM-8863,
  RM-8913, RM-8963.
- D14 security/capability ×16: RM-8014, RM-8064,
  RM-8114, RM-8164, RM-8214, RM-8264, RM-8364, RM-8414,
  RM-8464, RM-8614, RM-8664, RM-8714, RM-8764, RM-8814,
  RM-8914, RM-8964.
- D15 audit/provenance ×2: RM-8315, RM-8465.
- D16 observability ×14: RM-8016, RM-8066, RM-8116,
  RM-8166, RM-8416, RM-8516, RM-8566, RM-8666, RM-8716,
  RM-8766, RM-8816, RM-8866, RM-8916, RM-8966.
- D18 undo/recovery ×14: RM-8068, RM-8218, RM-8318,
  RM-8418, RM-8468, RM-8518, RM-8568, RM-8618, RM-8718,
  RM-8768, RM-8818, RM-8868, RM-8918, RM-8968.
- D19 collaboration/diff ×18: RM-8019, RM-8069, RM-8119,
  RM-8269, RM-8319, RM-8369, RM-8419, RM-8469, RM-8519,
  RM-8569, RM-8619, RM-8669, RM-8719, RM-8769, RM-8819,
  RM-8869, RM-8919, RM-8969.
- D20 versioning/migration ×17: RM-8020, RM-8220,
  RM-8270, RM-8320, RM-8370, RM-8420, RM-8470, RM-8520,
  RM-8570, RM-8620, RM-8670, RM-8720, RM-8770, RM-8820,
  RM-8870, RM-8920, RM-8970.
- D27 tutorial ×20: RM-8027, RM-8077, RM-8127, RM-8177,
  RM-8227, RM-8277, RM-8327, RM-8377, RM-8427, RM-8477,
  RM-8527, RM-8577, RM-8627, RM-8677, RM-8727, RM-8777,
  RM-8827, RM-8877, RM-8927, RM-8977.
- D31 native runtime ×20: RM-8031, RM-8081, RM-8131,
  RM-8181, RM-8231, RM-8281, RM-8331, RM-8381, RM-8431,
  RM-8481, RM-8531, RM-8581, RM-8631, RM-8681, RM-8731,
  RM-8781, RM-8831, RM-8881, RM-8931, RM-8981.
- D32 distributed worker (loopback) ×16: RM-8032,
  RM-8082, RM-8132, RM-8182, RM-8232, RM-8432, RM-8482,
  RM-8532, RM-8582, RM-8632, RM-8682, RM-8782, RM-8832,
  RM-8882, RM-8932, RM-8982.
- D33 cache/streaming ×18: RM-8083, RM-8133, RM-8183,
  RM-8233, RM-8283, RM-8333, RM-8383, RM-8483, RM-8533,
  RM-8583, RM-8633, RM-8683, RM-8733, RM-8783, RM-8833,
  RM-8883, RM-8933, RM-8983.
- D35 quality tiers ×19: RM-8035, RM-8085, RM-8135,
  RM-8185, RM-8235, RM-8285, RM-8335, RM-8385, RM-8435,
  RM-8485, RM-8535, RM-8585, RM-8635, RM-8685, RM-8785,
  RM-8835, RM-8885, RM-8935, RM-8985.
- D36 opt-in telemetry (local) ×20: RM-8036, RM-8086,
  RM-8136, RM-8186, RM-8236, RM-8286, RM-8336, RM-8386,
  RM-8436, RM-8486, RM-8536, RM-8586, RM-8636, RM-8686,
  RM-8736, RM-8786, RM-8836, RM-8886, RM-8936, RM-8986.
- D37 cost controls ×17: RM-8037, RM-8087, RM-8137,
  RM-8187, RM-8237, RM-8287, RM-8337, RM-8387, RM-8437,
  RM-8537, RM-8587, RM-8637, RM-8687, RM-8787, RM-8887,
  RM-8937, RM-8987.
- D38 approval gates ×14: RM-8038, RM-8088, RM-8138,
  RM-8188, RM-8288, RM-8338, RM-8388, RM-8438, RM-8538,
  RM-8588, RM-8638, RM-8688, RM-8788, RM-8988.
- D39 backup/recovery ×15: RM-8039, RM-8089, RM-8139,
  RM-8239, RM-8289, RM-8339, RM-8489, RM-8539, RM-8589,
  RM-8639, RM-8789, RM-8839, RM-8889, RM-8939, RM-8989.
- D40 concurrency ×17: RM-8040, RM-8090, RM-8140,
  RM-8240, RM-8340, RM-8440, RM-8490, RM-8540, RM-8590,
  RM-8640, RM-8690, RM-8740, RM-8790, RM-8840, RM-8890,
  RM-8940, RM-8990.
- D43 asset pipeline ×18: RM-8093, RM-8143, RM-8193,
  RM-8243, RM-8293, RM-8343, RM-8393, RM-8443, RM-8493,
  RM-8543, RM-8593, RM-8643, RM-8693, RM-8743, RM-8793,
  RM-8843, RM-8943, RM-8993.
- D44 data privacy ×15: RM-8044, RM-8094, RM-8144,
  RM-8194, RM-8294, RM-8344, RM-8394, RM-8494, RM-8644,
  RM-8694, RM-8744, RM-8794, RM-8844, RM-8944, RM-8994.
- D48 acceptance ×19: RM-8048, RM-8098, RM-8148,
  RM-8198, RM-8248, RM-8298, RM-8348, RM-8398, RM-8448,
  RM-8498, RM-8548, RM-8598, RM-8648, RM-8698, RM-8748,
  RM-8798, RM-8848, RM-8898, RM-8948.
- D49 proof artifact ×17: RM-8049, RM-8099, RM-8149,
  RM-8199, RM-8249, RM-8299, RM-8349, RM-8399, RM-8449,
  RM-8549, RM-8599, RM-8649, RM-8699, RM-8799, RM-8899,
  RM-8949.

360 counted. If promoted after CI green, this wave
adds +360 over the 4,516 baseline (before parallel
waves are ledgered).

## Zeroed: 38 cells, with reasons

- D17 accessibility/localization ×18 (RM-8017, RM-8067,
  RM-8117, RM-8167, RM-8217, RM-8267, RM-8317, RM-8367,
  RM-8417, RM-8467, RM-8517, RM-8567, RM-8617, RM-8667,
  RM-8717, RM-8867, RM-8917, RM-8967): EN/BN labels are
  unmounted in any editor surface this wave may write,
  and the screen-reader/RTL verdict is the user's —
  fix-G precedent, zero. Next step: mounted editor
  label packs + user verdict.
- D46 deprecation ×20 (RM-8046, RM-8096, RM-8146,
  RM-8196, RM-8246, RM-8296, RM-8346, RM-8396, RM-8446,
  RM-8496, RM-8546, RM-8596, RM-8646, RM-8696, RM-8746,
  RM-8796, RM-8846, RM-8896, RM-8946, RM-8996): no
  production-specific deprecated API with a shipped
  warning exists; the only legacy alias
  (`preview_cancel`) is Domain A's deprecation subject
  and is not re-claimed per G workstream — distinct
  per workstream or zero. Next step: deprecate a real
  production API in shipped code with a warning, then
  execute it per workstream.

## Limits, stated plainly

- The dimension engines (D08/D13/D16/D18/D19/D33/D37/
  D38/D39/D40/D43/D44/D49) are new code in this file
  fed real per-workstream production artifacts; they
  are not yet wired into a shipped host path beyond
  the tests. D14/D20/D27/D31/D32/D35/D36/D48 execute
  shipped surfaces or real transports.
- D32 is same-host loopback dispatch with a real
  executor per job kind. Remote (non-loopback)
  transport with TLS/auth, a hosted queue, fleet
  registry, and multi-tenant hosting remain blocked-
  external and are not claimed; G11's tenant is a
  validated isolation field on a job, G10's budget is
  plan cost units, pack inspect/apply validate and
  plan without spending money or provisioning.
- D36 is opt-in local telemetry to a loopback
  endpoint only; hosted telemetry, consent UI in the
  editor, and any off-device transport remain blocked
  and unclaimed.
- D08 interchange envelopes are the session JSON
  formats with named losses, not glTF/FBX/USD file
  round-trips (D42 territory, blocked-external).
- D20 legacy rows are constructed in the real legacy
  shape and digest-bound to the produced artifact,
  migrated by shipped code; no archived row from a
  past release exists.
- D35 tier plans are authored and profile-bound; no
  tier pixels are rendered or judged, and no visual
  quality claim is made. D48 acceptance is executed
  end-to-end on real state in CI, not a rendered demo;
  the user-visible demo verdict stays human. D49
  bundles are checksum-bound, not signed.
- Shipped examples are never mutated: pack/unpack and
  worker scratch live in temp dirs, removed after.

## Coordinator wiring

1. Add `pub mod adopt_g_wave4;` to
   `crates/rm-session/src/lib.rs` with the other
   `adopt_*` modules. No Cargo.toml/Cargo.lock change:
   all dependencies already exist (serde_json, std TCP;
   `adopt_g_surfaces::SURFACE_CASES` and
   `bind3_pack_job_adoption::migrate_job_row` are
   in-crate).
2. CI gates: `cargo fmt --all --check`,
   `cargo clippy --workspace --all-targets -- -D
   warnings`, `cargo test --workspace`. New tests:
   `partition_is_exact_and_surfaces_distinct`,
   `engines_on_real_production_subjects`,
   `d14_capability_gate_enforced_in_live_path`,
   `d27_tutorial_and_d31_native_reexecution`,
   `d32_loopback_worker_dispatch_per_job_kind`,
   `d35_tier_plans_and_d36_local_telemetry`. The D32/
   D36 tests bind ephemeral `127.0.0.1` ports and spawn
   worker/receiver threads; subject production starts
   real preview jobs (fallback adapter) and packs/
   unpacks in temp scratch.
3. Promote the 360 RM ids above only on CI green; the
   38 zeroed ids stay zero with the reasons given.
