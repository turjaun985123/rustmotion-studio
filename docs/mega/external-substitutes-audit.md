# External cells — local/loopback substitutes audit

Base: main `04c5428`, 9,709/10,000 ledger (9,520
enumerated). External remaining: **112** = Plan 1/2
external 70 (`remaining-plan12-wave9.md`) + A–H external
42 (D42 DCC/Blender 38, F16/F18 D32 streaming transport
2, D36 hosted telemetry 2; `remaining-pool-wave7.md`).
Docs/spec only — nothing here is implemented or counted,
no account created, nothing spent.

## Already counted honestly in local/loopback form (precedent)

These shapes were counted for A–H cells and are the
precedent any local-first claim below must match:
real execution, loopback/local only, non-loopback
refused, limit stated in the claim.

- **D32 worker dispatch (loopback TCP):** A/B 40,
  C/D 40, E/F 38, G 16, H 20 — same-host only, no
  remote transport/TLS/auth claimed.
- **D36 telemetry (consent + loopback):** A/B 40,
  E/F 38, G/H local legs — consent defaults off, event
  carries no scene content/user text/paths, non-loopback
  send refused. No hosted service claimed.
- **D42 DCC interchange (round-trip):** E/F 38 via the
  shipped exporter/importer (GLB/OBJ/USDA/glTF) with
  losses reported. Blender execution itself not claimed.
- **Local registries/indexes:** RMScript local directory
  registry (RM-1120), local plugin registry (RM-0955),
  marketplace guide with no payments/publisher accounts
  (`guide-h07-marketplace.md`, D26 guide only).
- **Cost without payment:** D37 budget-unit cost caps
  counted with explicit "no spend/payment claim".
- **HTTP surface loopback:** authenticated MCP over
  loopback with Origin guard, rate/size limits
  (RM-0810..0832 class).

## Could get an honest local-first version (spec for coordinator)

Each needs a coordinator ruling that the local-first
reading satisfies the item text (D32/D36 precedent), then
implementation + CI. Counts are Plan 1/2 items unless
noted; none is counted by this doc.

### Telemetry / crash reporting — 4 items
RM-0595, RM-1676, RM-1932 (opt-in telemetry), RM-1979
(crash reporting with consent/redaction).
Spec: consent gate default off; event schema with no
scene content, user text, or paths (asserted); collector
is a loopback-only HTTP/TCP sink writing JSONL locally;
revoke stops sends; redaction test on crash bundle.
This is exactly the counted D36 shape applied to
Plan 1/2 items. Strongest local-first candidates.

### Object storage / artifact backends — 6 items
RM-0661, RM-1757 (local/network/object backends behind
one interface), RM-0662 (S3-compatible multipart +
checksum), RM-0885 (asset source adapters), RM-1632
(remote import with checksum/retry/trust), RM-1662
(streaming/range requests), RM-0884 (download
retry/resume/cache).
Spec: one `ArtifactBackend` trait; filesystem backend
(real), loopback HTTP backend serving range requests
with ETag/checksum, resumable chunked upload/download
with server-side SHA-256 verification against the
loopback server. Honest limit: an in-process/loopback
S3-*shaped* endpoint is not AWS S3; RM-0662 counts only
if the ruling accepts "S3-compatible protocol executed
against a local endpoint" — otherwise it stays external
until a real bucket exists. The other six are closable
local-first without that stretch.

### Marketplace / registry / publishing (local index) — 9 items
RM-0344 (preset marketplace format), RM-0956, RM-1907
(curated index with signing/licensing/compatibility
metadata), RM-1925 (conformance tests), RM-1929
(distribution via local files/registries/marketplace),
RM-1933 (moderation/review policy), RM-1934 (usage
analytics with privacy controls), RM-1935, RM-1988
(partner guidelines/marks).
Spec: signed local index file (detached signature over
catalog digest, verify-before-install), license +
compatibility metadata schema, conformance test suite
run against fixture packages, moderation policy as
enforced review states in the local index tool, analytics
from local install logs only. Limit: no hosted store,
no publisher accounts, no payments — items whose text
requires those stay external (below). Signing here is
catalog signing with a local key; release signing is
D47/blocked-human, not this.

### Streaming / preview / share (loopback) — 6 items
RM-0625, RM-0626 (remote preview clients, low-latency
streaming), RM-1675 (authenticated private review),
RM-1793 (share links with expiry/scope/revocation),
RM-0685, RM-1778 (signed webhooks), RM-0686, RM-1779
(stable HTTP job API).
Spec: loopback HTTP server, token-authenticated,
expiring scoped share tokens with revocation list,
HMAC-signed webhook delivery to a loopback receiver
with replay window, range/streamed frame delivery.
Limit: same-host/LAN-shaped protocol proof; internet
hosting, TLS certificates, and NAT traversal are the
external remainder. F16/F18 D32/D36 (4 A–H cells) do
**not** close this way — their subject is XR/streaming
transport itself, and every prior wave kept them zero.

### Hosting-shaped docs/distribution (offline) — 6 items
RM-0972, RM-1970 (versioned docs), RM-0973, RM-1971
(docs search/offline), RM-0986, RM-1976 (container
images), RM-0987, RM-1977 (package-manager distribution).
Spec: docs bundle generated per version with local
full-text index, offline-readable output tested in CI;
container recipe built and smoke-run in CI if the runner
allows it; package-manager manifests (formula/spec)
validated locally. Limit: publishing to a registry/
store is external; producing and verifying the artifact
locally is not.

### DCC execution (A–H D42, 38 cells) — CI-image question
Not an account/spending item: Blender is absent on the
runner. Spec: add Blender to the CI image (apt), run
headless import/export of the shipped glTF/USDA fixtures,
assert scene/object counts round-trip. If the coordinator
accepts CI-installed Blender as genuine DCC execution,
up to 38 cells close; if a human-operated DCC seat is
required, they stay external. Same shape for RM-0992,
RM-1621, RM-1622, RM-1914, RM-1937 (Blender/DCC bridges).

## Truly external — account, service, spending, or third party

Do not create accounts or spend without the user's
explicit order naming the service.

- **Payments/spending:** RM-1042 (remote render cost
  estimate + approval before spending), RM-0693
  (approval gates for external upload/high cost) — the
  gate logic is local, the spend it gates is not;
  marketplace payments/publisher payouts (behind
  RM-0956/RM-1907 hosted reading).
- **Cloud/hosting:** RM-0682, RM-1775 (autoscaling),
  RM-0689 (cloud deployment recipes executed),
  RM-1744 (remote render via hosted job API),
  RM-0822, RM-1879 (mTLS/TLS with real certificates),
  update hosting/CDN behind RM-0988, RM-1930, RM-1978,
  RM-1871 (signed releases — also D47 signing/tag,
  blocked-human 152 A–H cells).
- **Third-party provider integrations:** RM-0446
  (royalty-free music), RM-0487 (speech-to-text),
  RM-0495 (caption translation), RM-1605 (FBX provider),
  RM-1606, RM-1624 (USD/USDZ provider/platform),
  RM-0993 (Figma/design-tool), RM-0836 (antivirus/
  content scanning service), RM-0675, RM-1770 (secret
  injection from a real secret manager), RM-0676
  (remote-worker sandboxing on real remote workers).
- **Community/partner:** RM-1982 (forums/discussion
  channels with moderation), RM-1794 (hosted
  notifications), partner certification behind
  RM-1935/RM-1988 marks.
- **XR/streaming transport:** F16/F18 D32 x2 + D36 x2
  A–H cells, plus their blocked-human XR siblings —
  needs device + transport, not a local substitute.

## Summary

Of 112 external: 36 Plan 1/2 items have a credible
local-first spec above (telemetry 4, storage 7,
marketplace/index 9, streaming/API 8, docs/distribution
8; coordinator to partition against the 70),
38 A–H D42 cells hinge on the CI-Blender ruling, and
the rest genuinely need an account, a hosted service,
spending, a third-party provider, or a device. Even
closing every local-first candidate leaves the program
short of 10,000 enumerated; external provisioning or
accepting <10,000 is unavoidable. No candidate here
should be counted from a spec — implementation, CI
green, and the local-first ruling first.
