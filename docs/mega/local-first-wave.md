# Local-first external substitutes wave

Base: main `fae665e`, counted 9,709/10,000. Branch
`wave/local-first`. This doc does not edit the
PROGRAM_STATUS.md ledger; the coordinator integrates
counting. Tag deferred; no accounts, spending, hosted
services, or external provisioning were used.

Partition of the 36 candidates from
`external-substitutes-audit.md` (exact, no overlap):
telemetry/crash 4, object storage 7, marketplace/local
index 9, streaming/share/webhook/API 8, offline
docs/distribution 8.

Implementation: `crates/rm-distributed/src/local_first.rs`
(real execution, std networking only), CLI surface
`rustmotion local-first {serve,telemetry,artifact,
marketplace,docs}` in `crates/rm-cli/src/local_first_cmd.rs`,
`Dockerfile`, `packaging/` manifests validated by
`scripts/validate-packaging.py`, CI job
`local-first-dist`, `docs/PARTNER_GUIDELINES.md`.

Standing limit for every claim below (D32/D36 precedent):
loopback/local only. The server refuses to bind a
non-loopback address, every client refuses to connect to
one, and no hosted service, TLS, account, payment, or
real AWS S3 is claimed. Test
`non_loopback_refused_everywhere` asserts this.

## Claimed: 33 items

### Telemetry / crash — 4 claimed
- RM-0595, RM-1676, RM-1932 (opt-in telemetry):
  `ConsentStore` persisted consent, default off;
  `TelemetryEvent` is an allowlisted feature token plus a
  count — scene content, user text, and paths cannot be
  represented, and `assert_clean` rejects forbidden keys;
  collector is the loopback server's `POST /telemetry`
  JSONL sink, which refuses payloads without consent.
  Evidence: `telemetry_consent_gate_and_collector`
  (off → nothing sent, grant → one sink line, revoke →
  nothing sent).
- RM-1979 (crash reporting, consent + redaction):
  `CrashReport::redact` keeps error kind and function
  names only; paths, home dirs, emails, and file:line
  locations are stripped and asserted absent from the
  serialized report and the collector sink.
  Evidence: `crash_report_redaction_asserted`.

### Object storage — 7 claimed
- RM-0661, RM-1757 (local/network/object backends, one
  interface): `ArtifactBackend` trait with `FsBackend`
  (local and network-filesystem roots) and
  `LoopbackHttpBackend` (object HTTP with Range + ETag).
  Evidence: `artifact_backends_one_interface` runs the
  same put/head/get/range/list/stream sequence on all
  three. Limit: the network-filesystem backend is a
  mounted-path root; no NFS/SMB protocol is exercised.
- RM-0662 (S3-compatible multipart + checksum):
  S3-shaped multipart against the loopback server —
  initiate, per-part `x-amz-checksum-sha256` verified
  server-side, complete with total SHA-256 verification,
  per-part retries, abort on failure. Honest label: this
  is the S3 multipart protocol shape executed locally,
  not AWS S3 and not SigV4-authenticated.
  Evidence: `s3_shaped_multipart_with_checksum_validation`
  (including a lying-checksum part refused with 400).
- RM-0885 (asset source adapters): `AssetSource` —
  local folder, project bundle (manifest-pinned digests,
  tamper refused), loopback object store.
  Evidence: `asset_source_adapters`.
- RM-1632 (remote import, checksum/retry/resume/trust):
  `import_remote` returns Verified/Unverified/Rejected
  trust states; checksum mismatch is Rejected before
  download. Evidence: `download_retry_resume_cache_and_trust`.
- RM-1662 (streaming/range): `get_range` on every
  backend, HTTP 206 + Content-Range, `stream_object`
  chunked streaming to a writer.
  Evidence: `artifact_backends_one_interface`.
- RM-0884 (download retry/resume/cache):
  `download_resumable` — `.part` resume, per-range
  retries, SHA-256 verify before install, ETag sidecar
  cache hit. Evidence: `download_retry_resume_cache_and_trust`
  (flaky backend + pre-seeded partial).

### Marketplace / local index — 8 claimed
- RM-0344 (character preset marketplace format):
  `PackageManifest` with kind `character-preset`, license
  and compatibility metadata, digest-pinned files;
  conformance requires a preset JSON with a `character`
  object. Evidence: `marketplace_conformance_suite_catches_bad_packages`.
- RM-0956, RM-1907 (curated index, signing/licensing/
  compatibility): `SignedIndex` — HMAC-SHA256 signature
  over the canonical catalog with a local key,
  verify-before-install, SPDX allowlist, engine compat
  range enforced at install. Limit: HMAC with a local
  key, not a public-key publisher identity; no hosted
  store or publisher accounts.
  Evidence: `marketplace_signed_index_install_and_moderation`
  (tampered index and wrong key refused).
- RM-1925 (conformance tests): `run_conformance` —
  name, semver, license allowlist, compat range, kind,
  files present and digest-pinned, preset payload.
- RM-1929 (distribution via local files/registries/
  marketplace): `install_from_index` from the signed
  local index; only Approved, compatible, conforming
  packages install.
- RM-1933 (moderation/review policy): enforced
  `moderation_transition` state machine
  (Pending→Approved/Rejected, Approved→Suspended,
  Suspended→Approved, Rejected→Pending); illegal
  transitions refused. Policy text in
  `docs/PARTNER_GUIDELINES.md`.
- RM-1934 (usage analytics, privacy controls): local
  install log records package + version + day bucket
  only; forbidden identity keys asserted absent;
  `analytics_summary` counts per package.
- RM-1935 (partner integration guidelines):
  `docs/PARTNER_GUIDELINES.md`, with its requirements
  enforced by the conformance suite and moderation
  machine above.

### Streaming / share / webhook / API — 8 claimed
- RM-0625 (remote preview clients, authenticated
  protocol): loopback server `GET /preview/frame/{n}`
  and `GET /preview/stream` (multipart/x-mixed-replace),
  bearer-token auth, ETag per frame. Limit: same-host
  loopback; no internet streaming, TLS, or NAT traversal.
  Evidence: `job_api_review_preview_and_auth`.
- RM-0626 (low-latency browser review, no raw paths):
  `GET /preview` serves a browser page referencing the
  stream; asserted to contain no filesystem paths.
  Limit: latency is loopback frame delivery, not a
  measured WAN budget.
- RM-1675 (authenticated private review): `/review/{id}`
  GET + approve/request-changes, 401 without token,
  foreign Origin refused (403).
- RM-1793 (share links expiry/scope/revocation/
  watermark): `POST /api/shares` mints HMAC share tokens
  scoped to one artifact with TTL and optional watermark
  (trailer + `X-RM-Watermark` header); expired and
  revoked shares return 410.
  Evidence: `share_links_expiry_scope_revocation_watermark`.
- RM-0685, RM-1778 (signed webhooks, replay protection):
  HMAC over `timestamp.body`, 300 s replay window,
  receiver-side event-id dedupe; job/review state
  changes emit to a loopback receiver.
  Evidence: `webhooks_signed_replay_protected_and_emitted`
  (replay, stale, and forged deliveries refused;
  end-to-end job.completed received and verified).
- RM-0686, RM-1779 (stable HTTP job API): `POST/GET
  /api/jobs`, cancel/complete, `GET /api/artifacts/{key}`,
  token auth, JSON records.

### Offline docs / distribution — 6 claimed
- RM-0972, RM-1970 (versioned docs, offline):
  `build_docs_bundle` writes `<out>/<version>/` pages +
  `index.json` (titles, SHA-256 per page, cross-links) +
  `versions.json` registry matched to the binary
  version; fully offline-readable.
  Evidence: `offline_versioned_docs_bundle_and_search`.
- RM-0973, RM-1971 (docs search, cross-linking): local
  inverted full-text index (`search-index.json`),
  `search_docs` AND-semantics queries, broken cross-links
  reported in the bundle.
- RM-0986, RM-1976 (container images): `Dockerfile`
  (multi-stage, non-root, ffmpeg + Vulkan runtime) built
  and smoke-run (`--version`, `local-first --help`) by
  the CI `local-first-dist` job. Limit: image is built
  and verified in CI, not published to a registry.

## Unclaimed: 3 items, with reasons

- RM-0987, RM-1977 (package-manager distribution):
  Homebrew formula, WinGet manifest, and Debian control
  file exist under `packaging/` and are validated in CI
  (`scripts/validate-packaging.py`: required fields,
  version agreement with the workspace, checksum shape),
  but distribution means publishing to a tap/registry/
  repository, which needs external accounts and a tagged
  release (tag deferred). Manifests ready; items stay
  unclaimed. Checksums in the manifests are placeholders
  to be replaced at release time.
- RM-1988 (partner guidelines and compatibility marks):
  guidelines are claimed as RM-1935, but compatibility
  marks imply a partner certification program that does
  not exist; issuing self-signed marks would be invented
  surface. Unclaimed until a real program exists.

## Limits summary

Loopback/local only throughout; no hosted store,
payments, publisher accounts, real S3, TLS certificates,
internet share links, registry publishing, or partner
certification. Catalog signing is local-key HMAC.
Golden images unchanged; no frames committed; Bangla
text untouched. Verification is CI only (no local
builds/tests per workspace law; `cargo fmt` run).
