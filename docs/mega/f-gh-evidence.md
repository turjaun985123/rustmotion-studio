# Phase F writer 4 — G+H remaining dimensions + real hosts

Branch `mega/f-gh` off main `38dd7bb` (ledger
1,975/10,000). **New files only**; nothing wired into any
`lib.rs`, no existing file edited, no local builds/tests
(workspace law: GitHub Actions CI is the judge after the
integrator wires the modules). Tests use injected IO
(recording/failing finish runner, memory/failing config
store, real journal encode+replay bytes, pure argv) and
are **unverified** until CI runs them.

Companion: `docs/mega/f-gh-cells.md` — file/cell map and
integrator wiring. This doc is the concrete evidence and
the honest remainder.

## What Phase E left, what this slice does

Phase E (`docs/mega/e-gh-evidence.md`, now wired in main)
bound five consumers over injected IO and named the real
hosts still missing. This slice writes those hosts:

| Phase E remainder | This slice | Real vs injected |
| --- | --- | --- |
| Real `rm-encoding` finishing encoder adapted to `ChunkEncoder` | `crates/rm-session/src/bind2_encoder_adapter.rs` | Real: platform→`DeliveryProfile` mapping, `FinishRequest` construction/validation, `RealFinishRunner` calling `encode_finish` + output stat + `sha256_file`, partial/zero/digest refusal. Injected in tests: `FinishRunner`, so no unit test claims a codec ran |
| Real server-config host for grant enforcement | `crates/rm-session/src/bind2_server_config.rs` | Real: versioned deny-by-default config document, atomic temp+rename `FileConfigStore`, revision+digest receipts, persisted check side, explicit revocation. Injected in tests: `ConfigStore`. Not a running server/OS sandbox |
| `PackJobStatus` leased/completed variants | `crates/rm-session/src/bind2_pack_job_status.rs` | `PackJobStatus2` model + transition table + legacy migration/lossy-downgrade + `StatusBook` overlay deriving from `PackState`+`LeaseBook` with conflict reporting. Adopting it inside `PackJobState` is the integrator edit, specified here |
| Coordinator table rebuild from journal replay | `crates/rm-distributed/src/bind2_journal_rebuild.rs` | Real fold over `exec_journal::Replay` with transition validation, quarantine/strict modes, expired-lease requeue+fencing, payload-resolver length checks, `seed_coordinator` through the public API. Journal bodies carry `payload_len`/`output_len` only — bytes are never invented |
| Worker binary/CLI surface beyond `host check` | `crates/rm-distributed/src/bind2_worker_cli.rs` | Complete `worker run|status|drain|help` surface logic: typed parse, stable `worker_cli_*` codes, loopback-only refusal, bounds, `RunLimits` mapping, JSON status/outcome rendering, argv round-trip. Wiring the `rm-cli` match arm + loop is integrator work |

## Remaining dimensions, honestly

Judged against `analysis/plan-3/00-dimensions.md` and the
prior claimed lists (pipeline/production/trust/security/
plugin/e-gh). This slice evidences 37 cells, of which 10
were not in any prior dimension list for their workstream
(see cells doc). The rest deepen already-claimed cells
from model/injected binding to real host. **Zero cells
closed, zero ledger movement** until wiring + CI green.

Dimension families still largely unclaimed across G+H,
and why this slice does not claim them:

| Dimensions | State after this slice |
| --- | --- |
| D01 outcome/scope, D26 docs, D27 tutorial, D28 template, D50 runbook | Docs exist per workstream (Phase E evidence + product docs); no new tutorial/template/runbook artifact here, so no new claim |
| D04 session API, D05 RMScript, D06 editor, D07 agent/MCP, D30 web, D31 native | No new surface in these crates; worker CLI logic is D29 only. Session/MCP/editor wiring of the new hosts is integrator work |
| D08 import/export | New evidence only where real: G15/G17 profile/container export shape. No new importer |
| D12 performance, D13 memory | No measurement in this slice; budgets remain model constants elsewhere. Nothing claimed |
| D17 accessibility/localization | Untouched here; Bangla/RTL evidence stays with Wave 19/20 + product docs |
| D19 collaboration/diff, D33 cache/streaming, D34 low-resource, D35 quality tiers, D36 telemetry, D37 cost, D38 approval, D40 concurrency, D41 plugin boundary, D42 DCC, D43 asset pipeline, D45 API compat, D46 deprecation | Only D35 (profile tiers) is directly evidenced, by the encoder adapter. The rest keep their prior model evidence; this slice adds no code for them |
| D22 integration, D23 golden, D24 fuzz/property, D25 CI gate | D22 evidenced at unit-integration level (adapter×`execute_delivery`, enforcer×`enforce_pending`, rebuild×real journal bytes×coordinator claim). No golden fixture, fuzz run, or CI gate is claimed — CI itself is the integrator step |
| D47 release gate, D48 acceptance demo, D49 proof artifact | D49 only as chunk digest receipts. No release/acceptance claim; signing keys and first tagged release remain blocked-human |

## Per-host evidence and limits

### Encoder adapter (G15/G17)

- Platform vocabulary matches the actuator's own
  validation (`social_renditions` platforms + loudness
  targets): `youtube→youtube-1080p`,
  `youtube-shorts→shorts-9x16`, `reels→reels-9x16`,
  `tiktok→tiktok-9x16`, `square→square-1x1`; a profile
  name passes through; loudness-only platforms
  (`spotify`, `apple-podcasts`, `broadcast-*`) are
  refused without an explicit override rather than
  silently assigned a rendition.
- One chunk = one validated `FinishRequest` (frame
  range, fps, profile codec/quality/scale/alpha/
  two-pass/container). Delivery ids are validated as a
  single safe path component before any output path is
  built. Receipts require non-zero bytes and a 64-hex
  SHA-256; partial encodes are refused.
- Limits: chunk files are standalone containers;
  concatenation and cross-chunk audio/subtitle muxing
  are not done (`audio_wav` passes through whole).
  `RealFinishRunner` is unexercised by unit tests by
  design — its evidence must come from a host-check /
  delivery run in CI with FFmpeg present.

### Server-config enforcer (G12/H01/H06)

- Persisted, versioned (`version: 1`), deny-by-default
  document; absence allows nothing, and the check side
  answers from the document alone, so enforcement
  survives restart. Segment-boundary prefixes,
  enabled-only plugins, `read|write|export` only.
- Idempotent re-enforce (same revision, no write),
  revision+digest receipts, corrupt/unknown-version
  config refused byte-identical, explicit revocation
  for security/plugin/script rules, atomic rename
  persistence. A failing store leaves grants
  `pending_server_config` through the real Phase E
  `enforce_pending` pass (tested).
- Limits: this is the config a server would enforce
  from, not a server, OS sandbox, or WASM runtime.
  Who may write the config file is filesystem policy,
  stated, not solved here.

### PackJobStatus model (G06/G07, D20)

- `PackJobStatus2` with serde-tagged states, full
  transition table (renewal only same holder+generation,
  terminal idempotence, no generic exit from
  `Cancelled`), `from_legacy` migration, and
  `to_legacy` returning `None` for leased/completed so
  a downgrade can never silently requeue finished work.
- `StatusBook` overlay derives status from
  `PackState`+`LeaseBook` today: completed fact beats a
  later cancel (conflict reported), cancel revokes a
  live lease (conflict + preserve obligation),
  completed facts survive the job row vanishing.
  Versioned JSON snapshot export/import.
- Limits: `PackState` is not mutated and actuator undo
  inverses are untouched. Adopting the enum in
  `PackJobState` + exhaustive matches + journal replay
  is integrator work with this as its specification.
  Outcomes for jobs absent from both state and a prior
  overlay cannot be enumerated (`LeaseBook` has no
  outcome iterator) — named, not hidden.

### Journal-replay rebuild (G06/G08/G14)

- Folds real replayed records in seq order, validating
  submit/claim/report/cancel transitions: orphan,
  conflicting-spec, claim-of-non-queued,
  report-from-non-holder, cancel-after-completion, and
  malformed bodies are quarantined with reasons (strict
  mode fails instead). Duplicate submit/report are
  idempotent; retry-after-cancel requeues fenced.
  Progress/artifact/checkpoint/snapshot records are
  counted as ignored, not mistaken for table state.
- Expired leases requeue with a generation bump at the
  injected `now_ms`. Payloads resolve through injected
  IO and must match journaled `payload_len` exactly.
- `seed_coordinator` submits only queued+resolved jobs
  through the public coordinator API (tested through to
  a real claim with payload bytes) and reports every
  skip. Leased/completed/cancelled restoration needs a
  `Coordinator::restore` constructor that does not exist
  yet — the exact integrator edit, not faked by
  replaying submits into a live journal.
- Limits: worker registrations are not journaled and
  not rebuilt. Output bytes are not in the journal;
  completed jobs rebuild with `output_len` only.

### Worker CLI surface (G07/G19, D29)

- `run|status|drain|help` typed parse with stable
  `worker_cli_*` error codes, hints, exit code 2, and
  `--json` error rendering. Required coordinator/
  worker-id/journal; tenant rule mirrors the
  coordinator; lease TTL 1s–1h, poll 10ms–60s,
  positive iteration bound.
- Non-loopback coordinators and `--allow-remote` are
  refused with `worker_cli_remote_refused`: the
  transport has no TLS/auth, so remote workers are a
  stated refusal, not a silent allow.
- `RunLimits` mapping, operator summary, stable JSON
  for status counts and run outcome, argv round-trip.
- Limits: logic only — no socket, no loop. The
  `rm-cli` arm wiring `run` to `TransportJobSource` +
  `WorkerHost`, and `status`/`drain` to a live
  coordinator/journal, is integrator work.

## Blocked / not claimed (unchanged)

Remote transport with TLS/auth, WASM plugin runtime, OS
confinement (`ApiGateOnly` stands), vault/secret
resolver, platform publishing, hosted multi-tenant
service, parallel multi-slot worker pool, snapshot
writer, signing keys/first tagged release, marketplace
hosting, Vega 7 real-GPU proof, real-display editor
verdict. None is advanced by this slice beyond the
five hosts above, and none is claimed.
