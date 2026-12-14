# Phase H writer 4 — G+H live adoption + WS16–20 partials closure

Branch `mega/h-gh` off main `84f89c2` (Phase G ledger
2,917/10,000). **New files only**; nothing wired into
any `lib.rs`, no existing file edited, no local
builds/tests (workspace law: GitHub Actions CI is the
judge after the integrator wires the modules). Tests
are written with injected IO and are **unverified**
until CI runs them.

Companion: `docs/mega/h-gh-evidence.md` — adoption
evidence, delivery semantics (RM-1800), honest limits.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-session/src/bind4_live_pack_state.rs` | 885 | 6 | `PackJobStatus2` in the state model: `AdoptedPackState` field-for-field `PackState` mirror, jobs owned by `AdoptedJobBook` sole mutator, `Inverse2`/`UndoEntry2`, enqueue/cancel semantics for leased/completed, `from_legacy`/`to_legacy` (row + undo blockers), versioned JSON, legacy/v2 `migrate_json`, `state_json` shape |
| `crates/rm-session/src/bind4_ws16_20_partials.rs` | 303 | 4 | 102 Phase G partials routed by next blocker (6 live-adoption, 58 integrator-wiring, 11 host-or-transport, 7 measurement-hardware, 7 human-external, 13 docs-prose); validator cross-checks Phase G catalog partial set exactly |
| `crates/rm-distributed/src/bind4_coordinator_storage.rs` | 716 | 5 | `LiveCoordinator`: restore as live storage (`new`/`restore` one type, no seed path), binding-protocol frames with legacy refusal shapes, snapshot export/import (no bytes, blocked payloads, generation floors, post-restore submits), journal-failure atomicity |
| `crates/rm-distributed/src/bind4_render_chunk_handler.rs` | 563 | 4 | `render_chunk` handler over injected `ChunkRenderer`: params validated pre-frame, deterministic per-frame SHA-256 manifest, stable-code frame failures, monotonic progress; `ExecutorSelection` (`--executor` logic) + `build_registry` selection↔handler pairing |
| `crates/rm-distributed/src/bind4_drain_poll.rs` | 513 | 3 | Drain poll in the loop: `DrainPoller` throttled/logged gate polling, `run_with_drain_poll` sliced `WorkerHost` driving with cumulative limits, signal-mid-run drain test |
| `docs/mega/h-gh-evidence.md` | — | — | Adoption evidence + delivery semantics + limits |
| `docs/mega/h-gh-cells.md` | — | — | This map |

Total: 5 Rust files, 2,980 lines, 22 unit tests;
2 docs.

## Cells addressed (code-exists, partial — claimed honest)

Cell = workstream base + dimension − 1
(`analysis/plan-3/00-dimensions.md`). Only dimensions
with direct code + test evidence in this slice are
listed. **Zero cells closed, zero whole items closed,
zero ledger movement.** All cell evidences below
overlap cells already claimed code-exists by prior
slices — this slice deepens them from adoption model
to live-type logic. Suggested integrator counting
after wiring + CI green + host exercise, following
the Phase G method: up to 4 execution instances (one
per live adoption exercised in `host check`), plus up
to 6 Plan 2 whole items on the live-adoption route
(RM-1751, RM-1753, RM-1756, RM-1765, RM-1774,
RM-1800) after row-by-row adjudication — not
dimension cells.

| Workstream | Dimensions evidenced | Evidence |
| --- | --- | --- |
| G06 job queue (8251) | D10 D16 D18 D20 D21 D39 | live state + coordinator storage, migration/downgrade, snapshot restore |
| G07 worker fleet (8301) | D10 D14 D16 D21 D29 | executor selection/capabilities, drain poll, lease fencing in state |
| G08 distributed render (8351) | D18 D21 D39 | render manifest digest, restore-as-storage round-trip |
| G14 backup/recovery (8651) | D18 D21 D39 | snapshot honesty, blocked payloads, generation floors |
| G15 encoding/finishing (8701) | D21 | selection pairing with encode kind (no codec run claimed) |
| G19 pipeline automation (8901) | D10 D16 D21 D29 | drain poll loop, selection JSON, stable executor codes |
| H01 security architecture (9001) | D14 D21 | capability-gated selection, param/traversal refusal inherited |
| H06 plugin SDK (9251) | D14 D21 | custom kind selection refusal without handler |

Cell IDs: RM-8260, RM-8266, RM-8268, RM-8270,
RM-8271, RM-8289, RM-8310, RM-8314, RM-8316,
RM-8321, RM-8329, RM-8368, RM-8371, RM-8389,
RM-8668, RM-8671, RM-8689, RM-8721, RM-8910,
RM-8916, RM-8921, RM-8929, RM-9014, RM-9021,
RM-9264, RM-9271.

## Integrator wiring (remaining)

1. `crates/rm-session/src/lib.rs`:
   `pub mod bind4_live_pack_state; pub mod
   bind4_ws16_20_partials;` No new dependencies.
2. `crates/rm-distributed/src/lib.rs`:
   `pub mod bind4_coordinator_storage; pub mod
   bind4_drain_poll; pub mod
   bind4_render_chunk_handler;` No new dependencies
   (`serde`, `serde_json`, `sha2` already in crate).
3. CI fix rounds (fmt/clippy/compile/tests) —
   formatting is hand-kept, `rustfmt` unavailable on
   this VM.
4. Live adoption edits, in dependency order:
   - `Session::pack_state: AdoptedPackState` (adopt
     via `from_legacy` at session load), actuator
     enqueue/cancel and panel dispatch onto its
     mutators, `Inverse2` in undo commit, retire
     `LeaseBook`/`StatusBook` reads; `state_json`
     consumers updated to status objects.
   - Host coordinator type swap to `LiveCoordinator`
     (restart = `restore`, delete seed path), point
     `host worker status` at its counts/report.
   - Register the real renderer (`ChunkRenderer` over
     the session render path) in `rm-cli`, add
     `--executor` to `host worker run` via
     `ExecutorSelection` + `build_registry`, advertise
     `capabilities_json` at registration.
   - `host worker run` drives `run_with_drain_poll`
     with a `DrainPoller` beside the worker journal;
     `host worker drain` writes the signal file (in
     addition to journaling) with a fresh nonce.
5. Host exercise before counting instances, extending
   `host check` (bind4): adopt a pack state with a
   live lease and finish it through the live state;
   restart-restore a `LiveCoordinator` and claim/report
   over frames; run one `render_chunk` job through the
   registry with the real renderer and verify the
   manifest; drain a running worker via the signal
   file mid-run.
6. Ledger adjudication: re-check the 6 live-adoption
   rows (RM-1751, RM-1753, RM-1756, RM-1765, RM-1774,
   RM-1800) and promote only those whose whole item
   text is met; partial-route tallies in
   `bind4_ws16_20_partials` tests must move with any
   reclassification.

## Remaining / blocked (honest)

- **Not built, not claimed:** remote (non-loopback)
  transport with TLS/auth (drain/render are same-host),
  WASM plugin runtime, OS confinement (`ApiGateOnly`),
  vault/secret resolver, platform publishing, hosted
  multi-tenant service, parallel multi-slot worker
  pool, project snapshot writer, chunk
  concatenation/audio slicing, HTTP jobs API, object
  storage backends, autoscale actuator.
- **Model gaps named in-module:** real renderer
  registration in `rm-cli`, `--executor` CLI flag,
  `Session::pack_state` field swap, host coordinator
  type swap, drain poll call site in `host worker run`.
- **WS16–20 remainder:** 102 partials routed (6/58/
  11/7/7/13); 115 model/docs + 16 blocked unchanged
  from Phase G.
- **Blocked-human/external (unchanged):** Vega 7
  real-GPU proof, real-display editor verdict,
  signing keys/first tagged release, marketplace
  hosting, commercial licensing decision, named D50
  owners.
