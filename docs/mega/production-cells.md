# Mega Phase A — Production / Cloud remainder slice

Branch `mega/production`, based on `origin/mega-write-all`
(`1b4d318`). Covers the Domain G workstreams the pipeline slice
(`docs/mega/pipeline-cells.md`, G04–G14/G19/G20) left unclaimed:
**G01, G02, G03, G15, G16, G17, G18**, plus finishing/delivery
scheduling, cost/budget, review/approval, archival, and
localization models.

**Code-exists only**: nothing here is closed in the ledger.
Modules are self-contained pure logic (injected time/day, no
I/O/network/process), not yet wired into `lib.rs`,
session/MCP/CLI/editor, or persistence — coordinator integrates
centrally in Phase B. Tests are written but **unverified** (no
local builds; CI is judge). Existing executors stay authoritative:
`rm-encoding/src/finishing.rs` (encode/manifest/batch),
`rm-audio/src/finishing.rs` (loudness/stems), and
`rm-compositor/src/subtitles.rs` (parse/format/caption QA) — these
packs judge and plan around them, they do not replace them.

Files (all new, disjoint; 4,575 lines, 50 unit tests):

| File | Lines | Tests | Covers |
| --- | ---: | ---: | --- |
| `crates/rm-encoding/src/pack_ingest.rs` | 976 | 11 | G01 asset identity/dedupe/relink/quarantine/derivatives; G02 DCC capability matrix, loss report, round-trip verdict; G03 format header, migration plan, reference graph |
| `crates/rm-encoding/src/pack_delivery.rs` | 777 | 8 | G15 rendition ladder/tiers/bitrate estimates; G17 social presets, naming, manifest verify, publish gate, archival retention |
| `crates/rm-encoding/src/pack_schedule_cost.rs` | 570 | 6 | finishing chunk plans/resume, encode-worker matching, cost/budget, retry policy, review/approval workflow |
| `crates/rm-encoding/src/pack_compliance.rs` | 438 | 5 | G18 license kinds/rights checks, credits, privacy checklist, compliance audit gate |
| `crates/rm-audio/src/pack_audio_qa.rs` | 567 | 6 | G16 loudness targets, QA verdict, sample stats/silence/phase, normalize decision, stems, ducking, sync, resample |
| `crates/rm-audio/src/pack_localization.rs` | 396 | 4 | locale normalize/fallback/RTL, dub timing fit, dub plan, per-locale mix completeness |
| `crates/rm-compositor/src/pack_subtitle_qa.rs` | 477 | 6 | G16 cue QA (CPS/gap/overlap/lines), Bangla-aware visible counting, safe area, contrast, track rules, karaoke, script coverage |
| `crates/rm-compositor/src/pack_localization.rs` | 374 | 4 | translation state machine, locale coverage, subtitle-locale blockers, layout planning, placeholder integrity |

## Plan 3 Domain G cells (code-exists, partial)

Cell id convention as in `pipeline-cells.md`: workstream base +
(dimension − 1), per `analysis/plan-3/07-production-cloud.md`
ranges and `analysis/plan-3/00-dimensions.md`. Only dimensions
with direct code + test evidence in this slice are claimed.

| Workstream | Dimensions claimed | Evidence |
| --- | --- | --- |
| G01 asset ingestion (RM-8001–8050) | D02 D03 D08 D09 D10 D11 D13 D15 D18 D21 D33 D43 | pack_ingest: `AssetRef`, `ImportRecord`, `validate_asset`, `DedupeIndex`, `best_relink`, `derivative_plan` + tests |
| G02 DCC interchange (RM-8051–8100) | D02 D08 D09 D10 D11 D15 D20 D21 D42 | pack_ingest: `format_capabilities`, `loss_report`, `round_trip_verdict`, `require_importable` + tests |
| G03 project format (RM-8101–8150) | D02 D03 D09 D10 D15 D18 D20 D21 D45 | pack_ingest: `FormatHeader`, `migration_plan`, `ReferenceGraph::validate`, `validate_header` + tests |
| G15 encoding/finishing (RM-8701–8750) | D02 D03 D09 D10 D11 D12 D15 D21 D32 D35 D37 D38 D39 D47 D49 | pack_delivery + pack_schedule_cost: ladder/tiers, chunk/resume, worker match, budget, publish gate, archive plan, manifest |
| G16 audio/subtitles (RM-8751–8800) | D02 D08 D09 D10 D11 D15 D17 D21 | pack_audio_qa + pack_subtitle_qa + both localization packs: QA verdicts, CPS/safe-area/contrast, track/stem rules |
| G17 delivery/publishing (RM-8801–8850) | D02 D03 D09 D11 D15 D17 D21 D28 D37 D38 D47 D49 | pack_delivery + localization packs: social presets, naming, manifest, locale blockers, publish gate |
| G18 compliance/licensing (RM-8851–8900) | D02 D09 D14 D15 D21 D38 D43 D44 D47 | pack_compliance: `check_rights`, `credits_block`, `privacy_blockers`, `compliance_audit` + tests |

### Claimed cell IDs (74)

- G01 (12): RM-8002, RM-8003, RM-8008, RM-8009, RM-8010,
  RM-8011, RM-8013, RM-8015, RM-8018, RM-8021, RM-8033, RM-8043
- G02 (9): RM-8052, RM-8058, RM-8059, RM-8060, RM-8061,
  RM-8065, RM-8070, RM-8071, RM-8092
- G03 (9): RM-8102, RM-8103, RM-8109, RM-8110, RM-8115,
  RM-8118, RM-8120, RM-8121, RM-8145
- G15 (15): RM-8702, RM-8703, RM-8709, RM-8710, RM-8711,
  RM-8712, RM-8715, RM-8721, RM-8732, RM-8735, RM-8737, RM-8738,
  RM-8739, RM-8747, RM-8749
- G16 (8): RM-8752, RM-8758, RM-8759, RM-8760, RM-8761,
  RM-8765, RM-8767, RM-8771
- G17 (12): RM-8802, RM-8803, RM-8809, RM-8811, RM-8815,
  RM-8817, RM-8821, RM-8828, RM-8837, RM-8838, RM-8847, RM-8849
- G18 (9): RM-8852, RM-8859, RM-8864, RM-8865, RM-8871,
  RM-8878, RM-8893, RM-8894, RM-8897

Total claimed G cells in this slice: **74** (code-exists/partial,
not closed). Combined with the pipeline slice's 119, Domain G
code-exists coverage is 193 of 1000 cells; the remaining 807
cells (all other dimensions of G01–G20: editor/agent/CLI/web
surfaces, integration/golden/fuzz/CI proof, docs/tutorials,
telemetry, plugin boundaries, acceptance demos, runbooks, …)
are **not** claimed by either slice.

## Honest limits

- Models judge caller-supplied facts; nothing probes files,
  decodes media, encodes, uploads, or publishes. Platform
  loudness/social limits and codec-efficiency/expansion factors
  are planning constants to re-verify, not measurements.
- Visible-character counting discounts common combining ranges
  (incl. Bengali virama/vowel signs) but is not full grapheme
  segmentation. Script detection is coarse ranges, not CLDR.
- License logic is bookkeeping, not legal advice; unknown
  licenses block distribution by design.
- Cost/budget uses caller-supplied rate cards; review workflow
  is a single-process state machine (generic queue/lease/collab
  machines are in the pipeline slice — no double claim).

## Remaining / blocked (Phase B integration)

- Wire the 8 modules into their crates' `lib.rs`; run CI;
  fix any compile/clippy/fmt fallout there (unverified here).
- Session/MCP/CLI/editor surfaces for ingest preflight, delivery
  planning, QA verdicts, publish/compliance gates (D04–D07,
  D26–D30 dimensions, unclaimed).
- Adapters: probe facts from real asset import, measurements
  from `rm-audio` finishing, cue lists from `subtitles.rs`,
  manifest hashes from `rm-encoding` finishing; then integration
  + golden fixtures (D22/D23) and an end-to-end finishing/
  delivery acceptance run (G15/G17 D48, G20).
- Real DCC round-trip execution against glTF/USD fixtures;
  FBX/Alembic/Blend remain typed-unsupported.
- External-service dependent: platform publishing APIs, hosted
  review, translation services — none claimed.
