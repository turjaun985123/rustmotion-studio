# Phase D Writer 1 — Execution hosts, local-first (d-hosts)

Branch `mega/d-hosts` off main `8cdb630` (ledger 1559/10000).
Scope from `PROGRAM_STATUS.md` Remaining/blocked and
`docs/mega/c-exec-cells.md`: "Execution hosts: pipeline
socket/pipe transport + journal file host + worker process,
plugin WASM runtime / OS confinement (subprocess/native is
an API gate, not an OS sandbox)". This slice builds the
local-first hosts that can honestly exist today: loopback
transport, journal file, worker loop, declarative plugin
execution, and the subprocess API gate. WASM runtime and OS
confinement are explicitly **not** built and not claimed.

**Law of this slice:** new files only, nothing wired into
any `lib.rs`, no existing file edited, no local builds/tests
(CI is the judge after the integrator wires the modules).
Unlike Phase C's pure cores, these hosts do real I/O: std
`TcpListener` on loopback, real journal files with
`sync_all`, real subprocess spawn/kill. Tests bind
`127.0.0.1:0`, use temp dirs, and spawn `sh` fixtures.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-distributed/src/host_transport.rs` | ~623 | 6 | Loopback-only `TcpListener` host over `exec_transport`: validated explicit bind + ephemeral `127.0.0.1:0` bind, non-loopback peer dropped pre-handshake, hello negotiation (fail-closed on version/required capability), framed send/recv with ack window + cumulative auto-ack, heartbeat consumption/liveness, corrupt bytes rejected without resync, goodbye |
| `crates/rm-distributed/src/host_journal.rs` | ~599 | 6 | Journal file host over `exec_journal`: create/open with replay recovery, torn-tail truncation to durable prefix, mid-journal corruption fails closed untouched, append executing the core fsync policy (terminal/artifact always `sync_all`), advisory single-writer lock file (never stolen), atomic compaction (temp + sync + rename) keeping snapshot marker as chain anchor + post-snapshot records re-chained with original seqs |
| `crates/rm-distributed/src/host_worker.rs` | ~697 | 5 | Runnable worker loop over `exec_worker`: injected `JobSource` (coordinator binding), `JobExecutor` (blanket impl for closures), `Clock`, `Sleeper`; register/claim/execute/report, empty-claim backoff through the sleeper, expired-at-grant leases never executed/reported, executor panic caught and reported as failure, bounded `RunLimits`, `LocalQueueSource` in-memory binding, `SystemClock`/`ThreadSleeper` production bindings |
| `crates/rm-plugin/src/host_declarative.rs` | ~904 | 7 | Declarative plugin execution (real confinement: no plugin code runs): load validation + grant-subset-of-declared law, activation plan with withheld contributions, command/agent-tool dispatch with approval gate + JSON-schema arg validation + session capability/budget admission, localized titles, panel rendering from typed widgets against host state (slider clamp, foreign button command refused), template reads through sandbox mount verdict + canonical-path symlink check + size cap, violation escalation |
| `crates/rm-plugin/src/host_subprocess.rs` | ~767 | 5 | Subprocess plugin host, **API gate only, not an OS sandbox**: spawn refused without explicit approval, command array no shell, env cleared except sandbox-allowlisted names, cwd pinned to project root, NDJSON protocol with id checking, capability admission before send, response-line cap, timeout kills child, plugin error = fault not crash, requested host actions evaluated via `exec_sandbox` (allowed file/env performed by host; network/spawn/clipboard verdict-only, never performed), revoke/terminate/drop kill the child |

Total: 5 files, ~3,590 lines, 29 unit tests (written, not
run locally; CI after wiring).

## Cell / item mapping (code-exists only)

| Area | Items touched | Evidence | Still missing for closure |
| --- | --- | --- | --- |
| Pipeline transport host | RM-1752, RM-1753, RM-1765, RM-1779; G06/G07/G08 x D32 | host_transport loopback listener/handshake/ack/heartbeat over real sockets in tests | Integrator wiring (`pub mod host_transport`), session/MCP/CLI surface, coordinator binding speaking these frames, chaos/reconnect run |
| Journal file host | RM-1751, RM-1756, RM-1774, RM-1777; G06/G09/G14 x D18/D39 | host_journal recovery/truncation/fsync/lock/compaction over real temp files | Wiring, crash-recovery integration test against a killed process, snapshot writer producing the marker |
| Worker process loop | RM-1753, RM-1754, RM-1764, RM-1775; G07/G08 x D32 | host_worker loop with injected executor/source/clock; panic + lease-expiry handling | Wiring, worker binary/CLI subcommand, transport+journal-backed `JobSource`, parallel (multi-slot) execution — synchronous here, not claimed |
| Plugin declarative execution | RM-1904, RM-1905, RM-1911..1917, RM-1927; H06 x D14/D15/D40 | host_declarative dispatch/render/template over `exec_host`+`exec_sandbox` | Wiring, session/editor/MCP surfaces consuming dispatches and rendered panels |
| Plugin subprocess API gate | RM-1904, RM-1905, RM-1909, RM-1910; H06 x D14/D44 | host_subprocess spawn/gate/timeout-kill/action verdicts, approval-required | Wiring, session/CLI/MCP surfaces; WASM runtime and OS confinement remain unbuilt — subprocess stays `ApiGateOnly` |

## Remaining / blocked (honest)

- **Integrator wiring:** declare the modules in their crate
  `lib.rs` files (rm-distributed: `host_transport`,
  `host_journal`, `host_worker`; rm-plugin:
  `host_declarative`, `host_subprocess` — note
  `host_subprocess` uses `host_declarative::
  capability_grant_string`, so wire both), run CI
  (fmt/clippy/test), fix fallout. No new dependencies:
  std + serde/serde_json already in both crates.
- **Not built, not claimed:** WASM plugin runtime, OS
  confinement for subprocess/native, remote (non-loopback)
  transport, TLS/auth for workers, parallel multi-slot
  worker execution, autoscale actuator, snapshot writer.
- **Bindings still owed:** a `JobSource` over
  host_transport + host_journal, worker CLI/session/MCP
  surfaces, editor consumption of declarative panels/
  dispatches. Until then these are host libraries with
  tests, 0 cells newly closed by this slice alone.
- **Blocked-human/external:** Vega 7 real-GPU proof,
  real-display editor verdict, signing keys/first tagged
  release — unchanged from Phase C.
