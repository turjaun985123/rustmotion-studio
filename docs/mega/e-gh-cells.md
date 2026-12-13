# Phase E writer 4 — G+H evidence + host bindings/consumers

Branch `mega/e-gh` off main `0487a33` (ledger
1,581/10,000). **New files only**; nothing wired into any
`lib.rs`, no existing file edited, no local builds/tests
(workspace law: GitHub Actions CI is the judge after the
integrator wires the modules). Tests are written with
injected IO (scripted frame channel, recording/failing
journal, fake encoder, fake enforcer, injected time) and
are **unverified** until CI runs them.

Companion: `docs/mega/e-gh-evidence.md` — concrete
per-workstream evidence for all 40 G+H workstreams with
honest limits. This file maps the new binding code.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-distributed/src/bind_job_source.rs` | 891 | 8 | Binding protocol payloads (versioned JSON, request-id matched), injected `FrameChannel`/`JournalSink` traits with real impls for `host_transport::Connection` + `host_journal::JournalFileHost`, `TransportJobSource` implementing `host_worker::JobSource`: register/claim/heartbeat/report/release, claim journaled before execution (journal failure releases lease + refuses), terminal report journaled before wire send, duplicate report re-sends wire only, conflicting report refused, cancel notices queued for `take_cancels`, desync/timeout/unregistered fail closed, tenant scope on register |
| `crates/rm-distributed/src/bind_coordinator.rs` | 1,001 | 7 | Coordinator leasing queued jobs: submit (idempotent, conflicting spec refused, requeue-after-cancel retry), priority-then-oldest claim, tenant-scoped workers, lease TTL + heartbeat renewal, expiry/release/cancel fencing generations, exactly-once terminal report, cancel revoking lease with preserve-artifacts obligation, journal-before-state-change on submit/claim/report/cancel (journal failure = no state change), `handle_frame` answering the binding protocol |
| `crates/rm-session/src/bind_worker_lease.rs` | 607 | 5 | Worker leasing `Queued` pack jobs: `LeaseBook` over `PackState` (priority order, tenant/kind filter, TTL, heartbeat, fencing generations, exactly-once finish, release, expiry reclaim), cancel reconciliation revoking leases with preserve obligation, explicit `forget_outcome` for retry-after-cancel; does not mutate `PackState` (`PackJobStatus` has no leased/completed variant — see Remaining) |
| `crates/rm-session/src/bind_delivery_encoder.rs` | 509 | 5 | Delivery encoder plan execution: plan validation (contiguous coverage, index order, chunk sizes) and resume-set validation before any encoder call, injected `ChunkEncoder`, per-chunk receipt cross-check (index/range/bytes/digest shape/output name), stop-at-first-failure with partial receipts for resume, status flips `scheduled` → `encoded` only when every chunk verified, else `encode_failed` |
| `crates/rm-session/src/bind_grant_enforcement.rs` | 536 | 4 | Grant enforcement: injected `GrantEnforcer`, security grants flip `pending_server_config` → `enforced` only on receipt (failure stays pending, pass continues, unknown state refused unsent), revoked/uninstalled plugin grants never pushed, check side — pending allows nothing, segment-boundary path prefixes, plugin enabled-only, script `write_capable` re-derived (tampered flag denies all) |
| `docs/mega/e-gh-evidence.md` | 109 | — | 40-workstream concrete evidence table (G01–G20, H01–H20) with status key and honest limit/next proof per row |

Total: 5 Rust files, 3,544 lines, 29 unit tests; 2 docs.

## Protocol / design decisions worth integrator review

- Lease heartbeats ride `ClaimRequest` frames with
  `op = "heartbeat"`, **not** `MessageKind::Heartbeat`:
  `host_transport::Connection::recv` consumes heartbeat
  frames internally for liveness and never returns them,
  so a renewal sent that way could never be answered.
- Heartbeat/release/register append no journal record:
  `RecordKind` has no such kind, and reusing
  `JobCancelled`/`Checkpoint` would corrupt replay
  (`open_keys` semantics). Submit/claim/terminal/cancel
  are journaled, before the state change they describe.
- `rm-session` has no `rm-distributed` dependency, so
  `bind_worker_lease` defines `LeasedPackJob` (same shape
  as `ClaimedJob`) instead of importing it; adapting at
  the crate boundary is integrator work. Adding the
  dependency is also an integrator call, not made here
  (new-files-only law).
- Delivery/plugin/script enforcement state: `DeliveryState`
  status is flipped by the executor (the field exists for
  host reports); plugin/script grant sets have no enforced
  marker in `PackState`, so they re-enforce idempotently
  per pass. Both asymmetries are documented in-module.

## Cells addressed (code-exists, partial — claimed honest)

Cell = workstream base + dimension − 1
(`analysis/plan-3/00-dimensions.md`). Only dimensions with
direct code + test evidence in this slice are listed.
**Zero cells closed, zero ledger movement.** Of the 41
cell evidences below, 40 overlap cells already claimed
code-exists by the pipeline/production/security/plugin
slices — this slice deepens their evidence from model to
binding consumer; it does not re-claim them as new. The
one not found in prior dimension lists is H01×D21
(RM-9021, unit tests for grant-enforcement checks).
Suggested integrator counting after wiring + CI green,
following the Phase D method: up to 5 execution instances
(one per binding consumer exercised end-to-end), not
dimension cells.

| Workstream | Dimensions evidenced | Evidence |
| --- | --- | --- |
| G06 job queue (8251) | D02 D10 D15 D18 D21 D32 D40 | `bind_coordinator` + `bind_job_source` + `bind_worker_lease` tests |
| G07 worker fleet (8301) | D02 D09 D10 D14 D21 D32 | tenant-scoped claim/heartbeat/release, fencing |
| G08 distributed render (8351) | D02 D15 D18 D21 D32 D40 | claim→journal→report exactly-once path |
| G11 multi-tenant (8501) | D02 D14 D21 | tenant-scoped claim + lease filter tests |
| G12 secrets/sandbox (8551) | D02 D14 D21 | grant enforcement + check side (no vault/OS sandbox) |
| G15 encoding/finishing (8701) | D02 D09 D10 D21 D32 D39 | chunk-plan execution, resume, receipt verification |
| G17 delivery/publishing (8801) | D02 D09 D21 | delivery status only on verified receipts (no publishing) |
| H01 security architecture (9001) | D02 D09 D14 D21 | pending-allows-nothing, prefix boundaries, lifecycle gating |
| H06 plugin SDK (9251) | D14 D21 D41 | plugin grant enforcement, enabled-only check |

Cell IDs: RM-8252, RM-8260, RM-8265, RM-8268, RM-8271,
RM-8282, RM-8290, RM-8302, RM-8309, RM-8310, RM-8314,
RM-8321, RM-8332, RM-8352, RM-8365, RM-8368, RM-8371,
RM-8382, RM-8390, RM-8502, RM-8514, RM-8521, RM-8552,
RM-8564, RM-8571, RM-8702, RM-8709, RM-8710, RM-8721,
RM-8732, RM-8739, RM-8802, RM-8809, RM-8821, RM-9002,
RM-9009, RM-9014, RM-9021, RM-9264, RM-9271, RM-9291.

## Integrator wiring (remaining)

1. `crates/rm-distributed/src/lib.rs`:
   `pub mod bind_coordinator; pub mod bind_job_source;`
   (`bind_coordinator` imports protocol types from
   `bind_job_source` — wire both). No new dependencies:
   std + serde/serde_json already in the crate.
2. `crates/rm-session/src/lib.rs`:
   `pub mod bind_delivery_encoder; pub mod
   bind_grant_enforcement; pub mod bind_worker_lease;`
   No new dependencies.
3. CI fix rounds (fmt/clippy/compile/tests) — formatting
   is hand-kept, `rustfmt` unavailable on this VM.
4. End-to-end exercise before counting instances: a
   `host check`-style CI step pairing `Coordinator` +
   `TransportJobSource` over a real loopback `Connection`
   pair and a real `JournalFileHost`, driving
   `WorkerHost` claim→execute→report; session-side, a
   dispatch path that leases `Queued` pack jobs, executes
   a scheduled delivery through the real `rm-encoding`
   finishing encoder adapted to `ChunkEncoder`, and runs
   `enforce_pending` against the real server-config host.

## Remaining / blocked (honest)

- **Not built, not claimed:** remote (non-loopback)
  transport with TLS/auth, WASM plugin runtime, OS
  confinement (subprocess stays `ApiGateOnly`), vault/
  secret resolver, platform publishing, hosted
  multi-tenant service, parallel multi-slot worker pool,
  snapshot writer, coordinator table rebuild from journal
  replay.
- **Model gaps named in-module:** `PackJobStatus`
  leased/completed variants (lease outcomes live in
  `LeaseBook` until then), plugin/script enforced markers
  in `PackState`, chunked artifact transfer for payloads
  beyond the negotiated frame cap.
- **Blocked-human/external (unchanged):** Vega 7 real-GPU
  proof, real-display editor verdict, signing keys/first
  tagged release, marketplace hosting, commercial
  licensing decision.
