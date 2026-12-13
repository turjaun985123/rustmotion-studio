# Acceptance demos and release gate (D48/D47, all domains)

Judge: `crates/rm-core/src/proof_acceptance.rs`;
evidence binding: `proof_manifest.rs`. A demo is
**Accepted** only when every blocking criterion passes
with evidence. Pending human/hardware verdicts are
`AwaitingVerdict` — reported as such, never rounded up.
Hardware criteria judged from CI llvmpipe or headless
browsers are `UndecidableHere` by construction; real-GPU
and real-display verdicts belong to the user's PC.

## Acceptance scripts per domain

Each script: run the scenario end-to-end, capture
stills/video + probe/manifest, judge criteria, attach a
`ProofManifest` (claim `AcceptanceDemo`: video + stills
+ human verdict required).

| Domain | Scenario | Blocking criteria (kind) |
| --- | --- | --- |
| A Agent | Agent builds fox-dialogue variant via MCP tools from a natural-language brief | Tools succeed without schema errors (Machine); no unapproved destructive action (Machine); result scene matches brief (HumanEyeball) |
| B Script | fox-story.rms builds 3-scene Bangla project, renders + exports MP4 | Edits applied atomically (Machine); VM == interpreter edits (Machine); Bangla conjuncts correct in stills (HumanEyeball) |
| C Render | Material-studio showcase render + pass outputs | Golden stats pass (Machine); stills inspected, flaws named (HumanEyeball); Vega 7 frame time (RealHardware) |
| D Rig/anim/sim | Rig + character + sim showcases | Pose/replay hashes deterministic (Machine); foot-plant/IK errors in tolerance (Machine); motion looks right (HumanEyeball) |
| E Editor | Cockpit workflow: open, edit, undo, preview, export | Vitest green (Machine); screenshot inspected EN+BN, no overflow (HumanEyeball); real-display interaction (RealHardware) |
| F Web | Export-web bundle in browser, seek + captions | Headless proof tier reported honestly (Machine); Bangla caption shaping (HumanEyeball); real-device playback (RealHardware) |
| G Pipeline | Three-scene distributed render + finishing batch | Missing-chunk assembly refused (Machine); ffprobe streams/duration/loudness (Machine); contact sheet inspected (HumanEyeball) |
| H Trust | Release dry-run: SBOM, checksums, compat matrix, rollback drill | Artifacts complete at claimed commit (Machine); rollback drilled (Machine); maintainer sign-off (HumanEyeball) |

## Release gate procedure (D47)

1. Collect per-domain `DomainGateInput` from real state:
   CI green at the release commit, golden passing, docs
   updated, migration checked, acceptance verdict.
2. `judge_release_gate`: CI and golden are
   **non-waivable**; docs/migration may be waived only
   with approver + reason + unexpired waiver.
3. Rollback plan judged (`judge_rollback`): previous
   version named, ordered steps, data boundary stated,
   drilled at least once.
4. Proof manifest (claim `Release`): CI run, test
   report, SBOM, checksums, human verdict — all at the
   release commit (`judge_manifest` freshness rule).
5. Tag only when gate is `Ready`; report the verdict,
   the manifest fingerprint, and every waived item.

## Remaining

Scripts above are written, not run as acceptance demos
for this pack; several scenarios exist as wave proofs
already and need re-judging under these criteria rather
than re-running. Human and hardware verdicts are owed
by the user and stay `AwaitingVerdict` until given.
