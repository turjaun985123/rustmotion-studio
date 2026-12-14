# Phase H writer 4 — G+H live adoption + WS16–20 partials closure

Branch `mega/h-gh` off main `84f89c2` (Phase G ledger
2,917/10,000). **New files only**; nothing wired into
any `lib.rs`, no existing file edited, no local
builds/tests (workspace law: GitHub Actions CI is the
judge after the integrator wires the modules). Tests
use injected IO (real `LeaseBook`, recording/failing
journals, injected frame renderer, temp-dir drain
signal files, fake clock/sleeper) and are
**unverified** until CI runs them.

Companion: `docs/mega/h-gh-cells.md` — file/cell map
and integrator wiring. This doc is the adoption
evidence, the delivery-semantics statement, and the
honest remainder.

## What Phase G left, what this slice does

Phase G wired the bind3 adoption models and counted 4
execution instances + 17 WS16–20 whole items. Its
ledger "Remaining / blocked" names exactly the live
adoption step for G+H; this slice writes all of it as
tested logic over the bind3 types, plus the closure
routing for the 102 partials Phase G left:

| Phase G remainder | This slice | Real vs injected |
| --- | --- | --- |
| `PackJobStatus2` inside the live `PackJobState` | `crates/rm-session/src/bind4_live_pack_state.rs` | `AdoptedPackState`: field-for-field `PackState` mirror with jobs owned by `AdoptedJobBook` (status-2 in every row, sole mutator), `Inverse2`/`UndoEntry2` undo vocabulary, enqueue/cancel semantics extended to leased (noop, never a second lease) and completed (re-enqueue refused), one-time `from_legacy` migration incl. undo stack, `to_legacy` refusal naming row **and** undo blockers, versioned JSON + legacy/v2 `migrate_json`, `state_json` shape with status objects + counts. Integrator swaps `Session::pack_state` type |
| `Coordinator::restore` as the live coordinator's storage | `crates/rm-distributed/src/bind4_coordinator_storage.rs` | `LiveCoordinator`: one type, `new`/`restore` constructors over the restored table as only storage — no seed path. Same binding-protocol frames/refusals as legacy `Coordinator`, so workers cannot tell fresh from restored except their pre-restart lease is honoured. Snapshot export/import with journal honesty (no payload/output bytes, blocked until exact-length resolve, generation floors kept, post-restore submits included). Failing journal leaves table unchanged |
| Real `render_chunk` handler registration + `--executor` selection | `crates/rm-distributed/src/bind4_render_chunk_handler.rs` | Handler over injected `ChunkRenderer` (integrator implements over session render path): params validated before any frame (unknown keys refused, bounds, closed profile set), ordered frame range, monotonic progress, deterministic per-frame SHA-256 manifest as result bytes, frame failure/empty/oversize abort with stable codes and no partial manifest. `ExecutorSelection` (`--executor` value logic) + `build_registry` pairing selection↔handlers with startup refusals both ways |
| Drain poll in the worker loop | `crates/rm-distributed/src/bind4_drain_poll.rs` | `DrainPoller` (injected-clock throttling, bounded decision log, stale/corrupt logged never obeyed) + `run_with_drain_poll` driving `WorkerHost` in bounded slices, polling between slices, `request_drain()` on fresh signal so current work finishes and nothing new claims. Limits cumulative across slices; outcome aggregates with real stop reason (`drained (signal)`) |
| WS16–20 remainder (102 partial) | `crates/rm-session/src/bind4_ws16_20_partials.rs` | Every partial routed by next blocker: 6 live-adoption (this slice), 58 integrator-wiring, 11 host-or-transport, 7 measurement-hardware, 7 human-external, 13 docs-prose. Validator cross-checks the table against the Phase G catalog partial set exactly. Zero closed here |

## Delivery semantics (RM-1800)

Stated once, matching the code above and bind3:

- **Exactly-once** (terminal facts): a job's completion
  is recorded once. Duplicate reports with the same
  outcome are idempotent successes; conflicting
  outcomes are refused. This holds across restarts:
  restored completed jobs judge duplicates by
  success + output length, because output bytes were
  never journaled. Undo never un-completes a job, and
  re-enqueue of a completed dedupe key is refused —
  finished work is not silently re-run.
- **At-least-once** (delivery of work): a claimed job
  may execute more than once if its lease expires or
  its worker dies mid-run; fencing generations ensure
  only the current holder's report lands, and the
  render manifest is deterministic so a re-run commits
  identical bytes. Journal replay is at-least-once:
  duplicate terminal events fold idempotently.
- **Best-effort** (signals and progress): drain
  signals, progress permille, heartbeats and operator
  logs may be lost, throttled or stale without
  corrupting job state. A stale or corrupt drain
  signal never drains a worker; a lost heartbeat only
  costs the lease, which expiry then fences. Nothing
  best-effort is ever load-bearing for a terminal fact.

## Per-adoption evidence and limits

### PackJobStatus2 in state (G06/G07, WS16)

- The split-brain Phase G left — state says `queued`,
  side books know leased/completed — is closed in the
  model: every consumer of `AdoptedPackState::jobs()`
  or `to_json()` sees the true status, and the book
  remains the only mutator.
- Downgrade honesty extends to the undo stack: a
  leased/completed restore inverse blocks downgrade by
  job id, so an operator cannot strand an
  unrepresentable undo by downgrading rows only.
- Limits: `Session`, actuator dispatch, panel
  translation and journal replay in `lib.rs` are
  untouched (new-files law). Until the field swap
  lands, `LeaseBook`/`StatusBook` remain live.

### Coordinator restore storage (G06/G08/G14, WS16)

- Fresh and restored coordinators are the same type
  running the same code; the seed-only-queued path has
  no equivalent here, so a restart cannot silently
  drop leased/completed/cancelled jobs.
- Snapshot is a storage boundary, not a back door:
  bytes are absent by construction, blocked payloads
  and generation floors behave exactly as journal
  restore.
- Limits: legacy `Coordinator` still exists until the
  host swaps type and deletes seeding; worker
  registrations re-register; output bytes for
  pre-restart completions live in artifact storage.

### render_chunk handler + selection (G07/G08, WS16)

- Params are validated before any frame runs (test
  counts renderer calls: zero on refusal), unknown
  params refuse instead of silently defaulting, and a
  mid-chunk frame failure produces no manifest at all.
- Selection and handlers must match exactly at
  startup; advertised kinds are executable kinds.
- Limits: no renderer in this crate by design. Real
  renderer registration in `rm-cli`, the `--executor`
  flag on `host worker run`, and one end-to-end render
  job in `host check` are integrator wiring; until
  then "worker executes render jobs" is not claimed.

### Drain poll (G07/G19, WS16)

- Test proves the operator story end to end with
  injected IO: signal written during job-1, job-1
  finishes and reports, job-2/3 never claimed, stop
  reason `drained (signal)`, decision logged.
- Slicing cannot extend bounds: cumulative
  iterations/completions/idle-claims are recomputed
  per slice (test: `max_completed=2` runs exactly 2
  jobs at slice size 1).
- Limits: same-host signal file only; drain latency
  is bounded by slice size, not instantaneous;
  cross-host drain waits for authenticated transport.

### WS16–20 partials (102)

- Routing is accounting, not closure: 6 items ride
  this slice's wiring (RM-1751, RM-1753, RM-1756,
  RM-1765, RM-1774, RM-1800), 58 need only wiring of
  existing models, and the remaining 38 need a host/
  transport (11), measured hardware numbers (7), a
  human/external decision (7) or finished prose (13).
- The 115 model/docs and 16 blocked items from Phase G
  are unchanged by this slice and not re-routed here.

## Blocked / not claimed (unchanged)

Remote transport with TLS/auth, WASM plugin runtime,
OS confinement (`ApiGateOnly` stands), vault/secret
resolver, platform publishing, hosted multi-tenant
service, parallel multi-slot worker pool, snapshot
writer for projects, chunk concatenation/audio
slicing, signing keys/first tagged release,
marketplace hosting, Vega 7 real-GPU proof,
real-display editor verdict, named D50 owners,
measured D12 samples. None is advanced beyond the
four live-adoption modules above, and none is
claimed. **Zero cells closed, zero whole items
closed, zero ledger movement** in this slice.
Suggested integrator counting after wiring + CI green
+ host exercise, following the Phase G method: up to
4 execution instances (live state finish, restored
coordinator frame claim/report, real render_chunk job,
signal drain of a running worker), plus up to 6
WS16–20 whole items (the live-adoption route) after
row-by-row adjudication.
