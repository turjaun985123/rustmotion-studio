# Phase G writer 4 — G+H adoption + WS16–20 whole-item closure push

Branch `mega/g-gh` off main `0503e37` (ledger
2,615/10,000). **New files only**; nothing wired into
any `lib.rs`, no existing file edited, no local
builds/tests (workspace law: GitHub Actions CI is the
judge after the integrator wires the modules). Tests
are written with injected IO and are **unverified**
until CI runs them.

Companion: `docs/mega/g-gh-evidence.md` — adoption
evidence, item-by-item WS16–20 table (250 rows),
honest limits.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-session/src/bind3_pack_job_adoption.rs` | 1,033 | 7 | `PackJobStatus2` adoption: `PackJobState2`, `AdoptedJobBook` sole mutator (lease/heartbeat/finish/release/cancel/requeue, fencing, exactly-once), adoption from `PackState`+`LeaseBook` with completed tombstones, undo inverses refusing to un-complete, versioned journal events + replay, legacy-row migration, downgrade refusal with blockers |
| `crates/rm-session/src/bind3_ws16_20_catalog.rs` | 278 | 4 | Plan 2 WS16–20 whole-item catalog RM-1751..2000: 17 ready-candidates, 102 partial, 115 model/docs, 16 blocked; shape validator + pinned tallies/lists matching the evidence doc |
| `crates/rm-distributed/src/bind3_coordinator_restore.rs` | 1,101 | 6 | `Coordinator::restore` semantics: validated restore plan (quarantine refused by default, payload/fencing checks, expired-lease requeue), `RestoredCoordinator` mirroring live semantics for leased/completed/cancelled/blocked jobs, journal-before-change post-restore, live→journal→rebuild→restore round-trip test |
| `crates/rm-distributed/src/bind3_worker_executors.rs` | 802 | 7 | Worker executor kinds beyond echo: closed kind vocabulary, validated versioned envelope, capability-gated dispatch to injected handlers, monotonic progress, SHA-256 receipt output, legacy-echo opt-in, advertised-capabilities JSON, `JobExecutor` impl |
| `crates/rm-distributed/src/bind3_worker_drain.rs` | 418 | 4 | Live drain signal: atomic signal file beside journal, worker-id+nonce addressing, stale-signal refusal for new runs, corrupt-signal errors, `DrainGate` loop adapter |
| `docs/mega/g-gh-evidence.md` | — | — | Adoption evidence + 250-row WS16–20 item table + limits |
| `docs/mega/g-gh-cells.md` | — | — | This map |

Total: 5 Rust files, 3,632 lines, 28 unit tests;
2 docs.

## Cells addressed (code-exists, partial — claimed honest)

Cell = workstream base + dimension − 1
(`analysis/plan-3/00-dimensions.md`). Only dimensions
with direct code + test evidence in this slice are
listed. **Zero cells closed, zero whole items closed,
zero ledger movement.** All cell evidences below
overlap cells already claimed code-exists by prior
slices — this slice deepens them from host/overlay
to adoption model. Suggested integrator counting
after wiring + CI green, following the Phase D/E/F
method: up to 4 execution instances (one per adoption
exercised end-to-end in `host check`), plus up to 17
Plan 2 whole items (RM-1754, RM-1764, RM-1792,
RM-1795, RM-1857, RM-1858, RM-1869, RM-1885,
RM-1895, RM-1902, RM-1903, RM-1950, RM-1956,
RM-1975, RM-1984, RM-1985, RM-1987) after
row-by-row adjudication — not dimension cells.

| Workstream | Dimensions evidenced | Evidence |
| --- | --- | --- |
| G06 job queue (8251) | D10 D16 D18 D20 D21 D39 | adoption book + restore table, migration/downgrade, journal replay |
| G07 worker fleet (8301) | D10 D14 D16 D21 D29 | executor kinds/capabilities, drain signal, lease fencing |
| G08 distributed render (8351) | D18 D21 D39 | restore round-trip, executor envelope/receipt digest |
| G14 backup/recovery (8651) | D18 D21 D39 | restore plan validation, quarantine refusal, blocked payloads |
| G15 encoding/finishing (8701) | D21 | encode_chunk kind + envelope validation (no codec run claimed) |
| G19 pipeline automation (8901) | D10 D16 D21 D29 | drain signal file, capabilities JSON, stable executor codes |
| H01 security architecture (9001) | D14 D21 | capability-gated executor dispatch, traversal refusal |
| H06 plugin SDK (9251) | D14 D21 | custom executor registration + capability gate |

Cell IDs: RM-8260, RM-8266, RM-8268, RM-8270,
RM-8271, RM-8289, RM-8310, RM-8314, RM-8316,
RM-8321, RM-8329, RM-8368, RM-8371, RM-8389,
RM-8668, RM-8671, RM-8689, RM-8721, RM-8910,
RM-8916, RM-8921, RM-8929, RM-9014, RM-9021,
RM-9264, RM-9271.

## Integrator wiring (remaining)

1. `crates/rm-session/src/lib.rs`:
   `pub mod bind3_pack_job_adoption; pub mod
   bind3_ws16_20_catalog;` No new dependencies.
2. `crates/rm-distributed/src/lib.rs`:
   `pub mod bind3_coordinator_restore; pub mod
   bind3_worker_drain; pub mod
   bind3_worker_executors;` No new dependencies
   (`serde`, `serde_json`, `sha2` already in crate).
3. CI fix rounds (fmt/clippy/compile/tests) —
   formatting is hand-kept, `rustfmt` unavailable on
   this VM.
4. Adoption edits, in dependency order:
   - `PackJobState.status: PackJobStatus2` (adopt via
     `AdoptedJobBook::adopt_state` at session load),
     `Inverse::RestoreJob` row type, exhaustive-match
     updates, retire `LeaseBook`/`StatusBook` reads;
     replay `AdoptionEvent`s from the session journal.
   - `Coordinator::restore(rebuilt, journal, ttl,
     options)` from `RestorePlan::entries` (or adopt
     `RestoredCoordinator` storage); point restart and
     `host worker status` at restore instead of seed.
   - Register real render/encode handlers in `rm-cli`
     (render via session render path, encode via
     `bind2_encoder_adapter`), add `--executor`
     selection to `host worker run`, swap the echo
     closure for `ExecutorRegistry`.
   - Poll `DrainGate` in the worker loop
     (`request_drain()` on true); `host worker drain`
     writes the signal file in addition to journaling.
5. Host exercise before counting instances, extending
   `host check`: adopt a pack state with a live lease
   and finish it through the book; restart-restore a
   coordinator with leased+completed+cancelled jobs
   and finish the lease; run one `render_chunk` job
   through the registry with the real handler; drain
   a running worker via the signal file.
6. Ledger adjudication: re-check the 17
   ready-candidate rows in the evidence doc and
   promote only those whose whole item text is met;
   the catalog tallies in
   `bind3_ws16_20_catalog` tests must move with any
   reclassification.

## Remaining / blocked (honest)

- **Not built, not claimed:** remote (non-loopback)
  transport with TLS/auth (drain/executors are
  same-host), WASM plugin runtime, OS confinement
  (`ApiGateOnly`), vault/secret resolver, platform
  publishing, hosted multi-tenant service, parallel
  multi-slot worker pool, snapshot writer, chunk
  concatenation/audio slicing, HTTP jobs API, object
  storage backends, autoscale actuator.
- **Model gaps named in-module:** real render/encode
  handlers in `rm-cli`, `Coordinator::restore` as a
  constructor on the live type, `PackJobStatus2` in
  the live `PackJobState`, drain poll call site,
  executor `--executor` CLI flag.
- **WS16–20 remainder:** 102 partial + 115 model/docs
  items each name their gap in the evidence table;
  16 blocked on human/external/hardware (Vega 7
  baselines, signing keys, marketplace/Blender,
  community/a11y/RTL verdicts).
- **Blocked-human/external (unchanged):** Vega 7
  real-GPU proof, real-display editor verdict,
  signing keys/first tagged release, marketplace
  hosting, commercial licensing decision, named D50
  owners.
