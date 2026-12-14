# Adoption map — remaining 6,184 cells (from 3,816/10,000, main 86bc77d)

Source: docs/mega/fix-{a..h}-audit.md. Written code exists wired +
CI-tested; it counted zero where template-fed, invented-surface, or
external-surface. Adoption = real subject + real surface + live-path
enforcement + integration test. Counting rule unchanged (Phase G):
generic envelope / invented surface / unexecuted external surface = 0.

## Tranches

(a) Closable in CI by real-subject implementation + wiring (~5,400):
- Surface dimensions D04/D05/D06/D07/D29 mapped to the real session
  registry / RMScript builtins / MCP tools / editor panels / CLI verbs
  and EXECUTED in tests (A D29; B D04/D07/D29; C/D/E/F/G/H D04-D07/D29).
- Template-fed engines D08/D13-D19/D31/D33/D35/D37-D40/D43/D44/D48/D49
  fed real per-workstream subjects (pack/scene/session/render/editor/
  runtime types) and enforced in live paths.
- D02 catalog-only schemas as real types; D03/D10 pinned to shipped
  id rules / error codes; D20 migration of archived old fixtures;
  D25 per-workstream CI gates; D27 user-runnable tutorials executed
  in CI; D28 shipped template/preset content loaded in CI;
  D41 hooks executed through plugin runtime; D45 real API surface
  pinned; D46 real deprecated API with shipped warnings.
- D12 measured, provenance-labelled SOFTWARE samples in CI
  (hardware legs stay blocked, labelled software).
- D30 web: real headless-Chrome player proof in CI per workstream
  surface (WebGPU pixels / real browsers stay blocked).
- D32 distributed: real loopback worker dispatch (bind4 path) per
  workstream job kind (remote TLS transport stays blocked).
- D36 telemetry: opt-in consent UI + local-first sender to a local
  endpoint/file, executed in CI (hosted telemetry service blocked).
- D42 DCC: real glTF/USD/OBJ export-import round-trips in CI
  (Blender execution blocked — absent on runner).
- D48 acceptance: executed end-to-end scenario on real state in CI
  (user-visible demo verdict stays human).

(b) Closable by owner/runbook decisions (~200):
- D50 x~155: named ROLE owner (sole maintainer = user) + support
  path + escalation + runbook drill executed in CI. Not a fake
  person; if audit precedent (role strings = 0) is held, these move
  to (c) pending the user naming owners.
- D26 missing guides (H02/H07/H08 + G per-workstream), D01 sign-off
  prose already counted where authored.

(c) Blocked-human/external (explicit, never fake-closed):
- D47 signing keys + v0.2.0 tag + tagged-release proof (~152):
  user decision + keys.
- D12 hardware legs: Vega 7 GPU, real display/browser/XR/mobile
  measurements (user hardware).
- D23 table-only image verdicts (C x8 + E/F/G/H goldens): human
  image judgement bound to table hash.
- D17 screen-reader / D31 real-display / a11y / RTL verdicts: user.
- External services: marketplace hosting/payments, update hosting,
  forum ops, hosted telemetry, remote TLS worker transport, object
  storage, vault, multi-tenant hosting, platform publishing,
  partner certification, moderation/support staffing, training.
- Blender execution (absent on CI runner).

## Wave order (highest yield first)
1. Surfaces A-D (D04/D05/D07/D29 execution).
2. Surfaces E-H + D06 editor panels.
3. Real-subject engines per domain (D08/D13-D19/D33/D37-D40/D43/D44).
4. D27/D28/D41/D45/D46/D20/D02/D03/D10/D25/D49/D48 tranches.
5. D12 software samples, D30 Chrome, D32 loopback, D36 local
   telemetry, D42 round-trips.
6. D50 role-owner + drills, D26 guides. Then final blocked report.
