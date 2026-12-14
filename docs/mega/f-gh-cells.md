# Phase F writer 4 — G+H remaining dimensions + real hosts

Branch `mega/f-gh` off main `38dd7bb` (ledger
1,975/10,000). **New files only**; nothing wired into any
`lib.rs`, no existing file edited, no local builds/tests
(workspace law: GitHub Actions CI is the judge after the
integrator wires the modules). Tests are written with
injected IO and are **unverified** until CI runs them.

Companion: `docs/mega/f-gh-evidence.md` — concrete
evidence, remaining-dimension accounting, honest limits.

## Files

| File | Lines | Tests | Contents |
| --- | ---: | ---: | --- |
| `crates/rm-session/src/bind2_encoder_adapter.rs` | 537 | 6 | Real `rm-encoding` adapter: platform→`DeliveryProfile` mapping (loudness-only refused without override), validated per-chunk `FinishRequest`, safe chunk output names, `FinishingChunkEncoder: ChunkEncoder` over injected `FinishRunner`, production `RealFinishRunner` (`encode_finish`, partial refused, stat + `sha256_file` receipt) |
| `crates/rm-session/src/bind2_server_config.rs` | 566 | 6 | Real server-config enforcer: versioned deny-by-default config, atomic temp+rename `FileConfigStore`, idempotent merge with revision+digest receipts, corrupt/unknown config refused untouched, persisted check side, explicit revocation; implements Phase E `GrantEnforcer` |
| `crates/rm-session/src/bind2_pack_job_status.rs` | 531 | 6 | `PackJobStatus2` leased/completed model: transition table with fencing/terminal rules, legacy migration + lossy-downgrade `None`, `StatusBook` overlay deriving from `PackState`+`LeaseBook` with conflict reporting, versioned JSON snapshot |
| `crates/rm-distributed/src/bind2_journal_rebuild.rs` | 760 | 6 | Coordinator rebuild from journal replay: transition-validated fold, quarantine/strict modes, expired-lease requeue+fencing, payload resolver length-checked (journal carries lengths only), `seed_coordinator` via public API with skip reasons |
| `crates/rm-distributed/src/bind2_worker_cli.rs` | 662 | 5 | Worker CLI surface logic: `run|status|drain|help` typed parse, stable `worker_cli_*` codes, loopback-only refusal, bounds/tenant validation, `RunLimits` mapping, JSON status/outcome, argv round-trip, usage text |
| `docs/mega/f-gh-evidence.md` | — | — | Evidence + remaining dimensions + limits |
| `docs/mega/f-gh-cells.md` | — | — | This map |

Total: 5 Rust files, 3,056 lines, 29 unit tests; 2 docs.

## Cells addressed (code-exists, partial — claimed honest)

Cell = workstream base + dimension − 1
(`analysis/plan-3/00-dimensions.md`). Only dimensions
with direct code + test evidence in this slice are
listed. **Zero cells closed, zero ledger movement.**
Of the 37 cell evidences below, 27 overlap cells already
claimed code-exists by prior slices — this slice deepens
them from model/injected binding to real host. The 10
not found in prior dimension lists for their workstream
are marked ★. Suggested integrator counting after
wiring + CI green, following the Phase D/E method: up to
5 execution instances (one per real host exercised
end-to-end), not dimension cells.

| Workstream | Dimensions evidenced | Evidence |
| --- | --- | --- |
| G06 job queue (8251) | D16 D18 D20★ D21 D39★ | status JSON, journal rebuild, status-2 migration, rebuild/seed tests |
| G07 worker fleet (8301) | D10 D16 D21 D29★ | worker CLI codes/JSON/parse tests |
| G08 distributed render (8351) | D18 D21 D39 | rebuild→seed→claim path |
| G12 secrets/sandbox (8551) | D15 D18★ D21 D44 | persisted config revision/digest, deny-by-default |
| G14 backup/recovery (8651) | D18 D21 D39 | replay fold, quarantine, expired-lease requeue |
| G15 encoding/finishing (8701) | D08★ D21 D22★ D35 D49 | profile/container export, adapter×`execute_delivery`, digest receipts |
| G17 delivery/publishing (8801) | D08★ D21 D22★ | delivery chunk encode end-to-end (no publishing) |
| G19 pipeline automation (8901) | D10 D16★ D21 D29 | worker CLI surface + JSON |
| H01 security architecture (9001) | D15 D18★ D21 D44 | persisted enforcement surviving restart |
| H06 plugin SDK (9251) | D15 D21 | plugin rules persisted + revoked refusal |

Cell IDs: RM-8266, RM-8268, RM-8270★, RM-8271,
RM-8289★, RM-8310, RM-8316, RM-8321, RM-8329★, RM-8368,
RM-8371, RM-8389, RM-8565, RM-8568★, RM-8571, RM-8594,
RM-8668, RM-8671, RM-8689, RM-8708★, RM-8721, RM-8722★,
RM-8735, RM-8749, RM-8808★, RM-8821, RM-8822★, RM-8910,
RM-8916★, RM-8921, RM-8929, RM-9015, RM-9018★, RM-9021,
RM-9044, RM-9265, RM-9271.

## Integrator wiring (remaining)

1. `crates/rm-session/src/lib.rs`:
   `pub mod bind2_encoder_adapter; pub mod
   bind2_pack_job_status; pub mod bind2_server_config;`
   No new dependencies (`rm-encoding`, `serde`,
   `serde_json`, `sha2` already in the crate).
2. `crates/rm-distributed/src/lib.rs`:
   `pub mod bind2_journal_rebuild; pub mod
   bind2_worker_cli;` No new dependencies.
3. CI fix rounds (fmt/clippy/compile/tests) — formatting
   is hand-kept, `rustfmt` unavailable on this VM.
4. Host exercise before counting instances, extending
   `host check` or a delivery/enforcement run:
   - encode one scheduled delivery through
     `FinishingChunkEncoder::real` with FFmpeg present
     and verify chunk files + receipts;
   - `enforce_pending` against
     `ServerConfigEnforcer<FileConfigStore>` on a temp
     path, then re-load and check allows/denies;
   - rebuild a coordinator journal written by a real
     claim/report/cancel run, seed, and claim;
   - wire `rustmotion worker` in `rm-cli` to
     `parse_worker_args` + `TransportJobSource` +
     `WorkerHost` (loopback), `status`/`drain` to the
     journal/coordinator.
5. Model adoption decisions (specified, not done here):
   `PackJobStatus2` inside `PackJobState` (undo inverses,
   exhaustive matches, journal replay), and
   `Coordinator::restore(rebuilt, journal, ttl)` so
   leased/completed/cancelled jobs restore instead of
   being reported as seed skips.

## Remaining / blocked (honest)

- **Not built, not claimed:** remote (non-loopback)
  transport with TLS/auth (worker CLI refuses it),
  WASM plugin runtime, OS confinement (`ApiGateOnly`),
  vault/secret resolver, platform publishing, hosted
  multi-tenant service, parallel multi-slot worker
  pool, snapshot writer, chunk concatenation/audio
  slicing across chunk boundaries.
- **Model gaps named in-module:** `Coordinator::restore`
  constructor, `PackJobStatus2` adoption in
  `PackJobState`, `LeaseBook` outcome enumeration,
  plugin/script enforced markers in `PackState`
  (Phase E), chunked artifact transfer beyond the
  negotiated frame cap.
- **Blocked-human/external (unchanged):** Vega 7
  real-GPU proof, real-display editor verdict, signing
  keys/first tagged release, marketplace hosting,
  commercial licensing decision.
