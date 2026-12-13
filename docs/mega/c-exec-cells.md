# Phase C Writer 4 — Execution wiring models (c-exec)

Branch `mega/c-exec` off main `8d75bbe` (ledger 1294/10000).
Scope from `PROGRAM_STATUS.md` Remaining/blocked:
"Execution wiring: pipeline transports/persistence/worker
processes, plugin sandbox enforcement (WASM/OS confinement)
and host execution, perf instrumentation hooks and measured
baselines, render-pack consumption by the GPU renderer" plus
"Product promotion: README rewrite, root SECURITY/CODE_OF_
CONDUCT/issue templates, installer/container/package-manager
channels, doc-check CI automation".

**Law of this slice:** new files only, nothing wired into any
`lib.rs`, no existing file edited, no local builds/tests.
Every module is pure/local-first logic over injected time and
caller-supplied bytes: no sockets, threads, filesystem, GPU
or process execution. These are the decision cores the host
processes will consult; they are **code-exists evidence, 0
cells closed** until the integrator wires them and CI proves
them. No performance number, confinement claim or channel
existence is asserted anywhere below.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-distributed/src/exec_transport.rs` | ~588 | 8 | Loopback-only endpoint law, frame codec (magic/version/kind/seq/len/checksum), incremental decoder (partial reads, sequence enforcement, corrupt/oversize refusal), hello negotiation (version/capability intersection, fail-closed), ack retransmit window, heartbeat liveness bands |
| `crates/rm-distributed/src/exec_journal.rs` | ~567 | 7 | Append-only journal format: header, hash-chained records, replay with torn-tail recovery vs mid-journal corruption fail-closed, resume without sequence reuse, fsync batching policy (terminal/artifact records always sync), snapshot/compaction plan, open-key reconciliation set |
| `crates/rm-distributed/src/exec_worker.rs` | ~453 | 7 | Worker loop state machine: register/claim/run/report/drain/stop/fault, slot accounting, deterministic claim backoff (worker-id spread), monotonic progress, lease expiry/loss handling, graceful drain (finish current, claim nothing), restart resume/abandon partition by lease validity |
| `crates/rm-plugin/src/exec_host.rs` | ~436 | 6 | Plugin host session enforcement: Loaded/Active/Suspended/Quarantined/Revoked/Terminated, exact-match capability admission (deny by default, denied probe counts double), call/wall/output budgets, fault budget → quarantine, operator release lands Suspended, revoke drops grants, bounded audit trail |
| `crates/rm-plugin/src/exec_sandbox.rs` | ~475 | 6 | Runtime sandbox verdicts: enforcement level by kind (WASM imports / declarative = real confinement; subprocess/native = API gate, labelled NOT an OS sandbox, explicit approval), path normalization blocking `..`/absolute/drive/backslash escapes, mount read/write, network host allowlist (wildcard-safe), env/spawn/clipboard deny-by-default, violation escalation ladder, resource-limit kill verdict |
| `crates/rm-core/src/exec_perf.rs` | ~436 | 7 | Instrumentation hooks core: nested spans over injected clock (self-time, unbalanced-span errors, depth cap), per-span stats + fixed-bucket histograms, counters/gauges with stable sorted snapshots, deterministic sampling, overhead guard that disables instrumentation over budget, label sanitization (no paths/secrets) |
| `crates/rm-core/src/exec_product.rs` | ~385 | 5 | Product promotion model: root file set (README/SECURITY/CODE_OF_CONDUCT/issue+PR templates/CHANGELOG/LICENSE) with required sections + placeholder detection, promotion blockers report, relative markdown link extraction + broken-link doc-check, RM-id reference validation, distribution-channel readiness gate (fails closed, named prerequisites per channel) |
| `crates/rm-render/src/exec_gpu_plan.rs` | ~519 | 5 | Render-pack GPU consumption plan: pass/resource validation (read-before-write, unknown/duplicate), barrier inference (RAW/WAR/WAW), transient slot aliasing by lifetime intervals with byte accounting, device-cap budget verdicts with named downgrades, timestamp-query slot allocation with honest unsupported/unmeasured reporting, readback staging ring with drop-instead-of-stall |

Total: 8 files, ~3,860 lines, 51 unit tests (written, not run).

## Cell / item mapping (code-exists only)

| Area | Items touched | Evidence | Still missing for closure |
| --- | --- | --- | --- |
| Pipeline transport | RM-1752, RM-1753, RM-1765, RM-1779; G06/G07/G08 x D32 | exec_transport codec/negotiation/ack/heartbeat | Real loopback socket/pipe host, session/MCP/CLI wiring, integration + chaos run against real processes |
| Pipeline persistence | RM-1751, RM-1756, RM-1774, RM-1777; G06/G09/G14 x D18/D39 | exec_journal format/replay/sync policy | File host (open/append/fsync/truncate), crash-recovery integration test, snapshot writer |
| Worker process | RM-1753, RM-1754, RM-1764, RM-1775; G07/G08 x D32 | exec_worker loop/drain/backoff/restart partition | Worker binary/process host, claim transport binding, autoscale actuator |
| Plugin host | RM-1904, RM-1905, RM-1927; H06 x D14/D15/D40 | exec_host session/budgets/fault quarantine/audit | Binding to subprocess host (rm-collab plugins) and/or WASM runtime; session/CLI/MCP surfaces |
| Plugin sandbox | RM-1905, RM-1909, RM-1910; H06 x D14/D44 | exec_sandbox verdicts/escalation/honesty levels | WASM engine choice + import wiring; OS confinement for subprocess/native (explicitly not claimed) |
| Perf instrumentation | RM-1803, RM-1804, RM-1811, RM-1828; C19 x D12/D16 | exec_perf spans/metrics/sampling/overhead guard | Hooks in eval/render loops, wgpu timestamp query-set wiring, measured baselines on user's Vega 7 (RM-1846/RM-1850, blocked-human) |
| Render-pack GPU consumption | RM-1804, RM-1807, RM-1829, RM-1830; C10/C11/C14/C19 | exec_gpu_plan barriers/slots/timestamps/staging | wgpu submission consuming the plan, golden images, real-GPU proof on user's PC |
| Product promotion | RM-1952, RM-1972, RM-1976..1978, RM-1984, RM-1985, RM-1987; H03/H04/H09 x D26/D47 | exec_product promotion set/doc-check/channel gate | Actual root files (README rewrite, SECURITY.md, CODE_OF_CONDUCT.md, .github templates — existing-tree edits for integrator), doc-check CI job, installer/container/package builds, signing keys |

## Remaining / blocked (honest)

- **Integrator wiring:** declare the 8 modules in their
  crate `lib.rs` files (rm-distributed: exec_transport,
  exec_journal, exec_worker; rm-plugin: exec_host,
  exec_sandbox; rm-core: exec_perf, exec_product; rm-render:
  exec_gpu_plan), run CI (fmt/clippy/test), fix fallout.
  Modules are self-contained (std only, no cross-module or
  new dependencies) to keep that step mechanical.
- **Execution hosts do not exist yet:** no socket listener,
  journal file writer, worker process, WASM runtime, OS
  sandbox, wgpu plan consumer or doc-check CI job is built
  by this slice — only their pure decision cores.
- **Blocked-human/external:** Vega 7 measured baselines and
  real-GPU render proof, signing keys/first tagged release,
  marketplace/container registry credentials, real-display
  and screen-reader passes.
- **Product promotion files themselves** are root-tree
  changes outside this slice's new-files-only scope; the
  model here is the gate they must pass, not the files.
