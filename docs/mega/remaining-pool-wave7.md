# Remaining zero pool, domains A-H — Wave 7 final sweep

Base: counted 7,548/10,000 (Wave 5 ledger) + Wave 6
pending 493 (surfaces 338 + D50 155) = 8,041.
Program remaining: 1,959. **Of those, 738 are in
domains A-H (RM-2001..10000); the other 1,221 sit in
RM-1..2000, outside A-H** and outside this sweep.
Cell id = domain base (A 2000 … H 9000) +
(workstream-1)*50 + dimension; "RM-4037..4987 step 50"
below enumerates a full dimension column exactly.

## Derivation (audited, not asserted)

Fix-audit zero pools: A 238, B 418 (398 in the audit
table + D50 x20, which the fix-B table omits — B
counted after fix is 582/1,000, so zero is 418),
C 661, D 641, E 686, F 686, G 768, H 864 = 4,962.
Adoption counted in A-H, as ledgered after
coordinator trims: Wave 1 307, Wave 2 392 (+1 WS16
item RM-1780 outside A-H), Wave 3 832, Wave 4 1,377,
Wave 5 823, Wave 6 pending 493 = 4,224.
4,962 - 4,224 = **738**. Per domain remaining:
A 22, B 50, C 164, D 45, E 48, F 145, G 102, H 162.
Cross-check: A-H counted 8,000-738 = 7,262;
RM-1..2000 counted 8,041-7,262 = 779 (778 at fix-
phase close + RM-1780), remaining 1,221. Total
738+1,221 = 1,959 ✓.

## Blocker classes

- **(a) Still CI-closable, implemented in Wave 7:
  212** (92 firm + 120 conditional, see
  `adopt-final-wave7.md`).
- **(b) Blocked-human: 304** — D47 signing/tag 152,
  D23 image verdicts 88, D12 hardware 4, D17
  screen-reader/no mounted label 3, F D31
  display/XR/framework 4, F16/F18 XR/streaming cells
  in D25/D41 4, and 49 further F16/F18 cells inside
  the product-surface dimensions below (XR/streaming
  is their first blocker even if a surface ships).
  D50 is **not** in this class only while the Wave 6
  role-owner ruling holds; if the named-person
  precedent is held, +155 move here (738 -> 893
  remaining, program remaining 1,959 -> 2,114).
- **(c) External service: 42** — D42 DCC/Blender
  aspect 38, F16/F18 D32 remote streaming transport
  2, D36 hosted telemetry 2. (Loopback/local shapes
  already counted in Waves 4/5 are not re-claimed;
  remote TLS worker transport, marketplace hosting/
  payments, update hosting and partner certification
  have no remaining A-H cell of their own — they sit
  behind the D42/D47/H-surface cells above.)
- **(a') CI-closable only after a shared-file product
  change: 180** — no shipped builtin/verb/panel/
  preset/deprecated API/old fixture/tier surface
  exists to execute; a new-module claim would be
  invented surface. Next step per dimension below.
  This wave is new-files-only, so none is claimed.

212 + 304 + 42 + 180 = 738 ✓. After Wave 7, if
promoted in full: 526 A-H cells remain zero.

## By dimension (exact counts; A-H split; class)

| Dim | n | Domains | Class / next step |
| --- | ---: | --- | --- |
| D02 schema | 1 | F1 | (b) F16 XR schema type |
| D04 command | 5 | F3 H2 | (a') ship session commands (F13 convert, H19/H20 metrics/research); F16/F18 (b) |
| D05 RMScript | 29 | B2 C3 D1 E3 F8 G7 H5 | (a') ship builtins in rm-script; F16/F18 (b) |
| D06 editor | 22 | C6 D4 G4 H8 | (a') mount real panels/sections |
| D07 MCP tool | 5 | F3 H2 | (a') register tools; F16/F18 (b) |
| D09 validation | 7 | G1 H6 | G1 (a) implemented; H6 (a') exact ws set not named in wave docs — catalog adjudication first |
| D11 determinism | 11 | G11 | (a) implemented |
| D12 performance | 4 | C2 F2 | (b) Vega 7 / real browser / XR-device measurements; software rejected for C19/C20 |
| D14/D16/D18/D19/D22/D27/D33/D43/D48/D49 | 2 ea = 20 | F16/F18 | (b) XR device / streaming transport; no genuine subject |
| D17 a11y/i18n | 3 | B1 C1 H1 | (b) no tied mounted label (B20/C15/H20) + screen-reader verdict is the user's |
| D20 migration | 21 | B6 F5 H10 | (a') no old fixture genuinely tied to the workstream; reuse = fake distinctness |
| D21 unit tests | 6 | H6 | (a') exact ws set not named in wave docs — catalog adjudication first |
| D23 goldens | 88 | C8 E20 F20 G20 H20 | (b) produced goldens judged by the user, bound to table/image hash |
| D25 CI gate | 2 | F16/F18 | (b) XR/streaming subject first, then a named step |
| D28 preset/template | 30 | A1 B4 C4 E5 F3 G5 H8 | (a') ship preset/template content tied to the workstream, load it; F16/F18 (b) |
| D29 CLI | 8 | A1 B1 D1 F2 H3 | (a') ship CLI verbs; F16/F18 (b); H incl. coordinator-trimmed H10 |
| D30 web | 80 | C20 D20 G20 H20 | (a) conditional, implemented (Wave 6 A/B Chrome shape) |
| D31 native | 44 | C20 F4 H20 | C/H (a) conditional, implemented; F4 (b) WebGPU/framework/XR/streaming display verdict |
| D32 worker | 2 | F16/F18 | (c) streaming transport |
| D35 quality tiers | 25 | F9 H16 | (a') no tiered output surface for the workstream; F16/F18 (b) |
| D36 telemetry | 2 | F16/F18 | (c) hosted/streaming telemetry transport |
| D37/D38/D39/D40 | 22 ea = 88 | C20 F2 ea | C80 (a) implemented; F16/F18 x8 (b) |
| D41 plugin | 2 | F16/F18 | (b) XR/streaming hook subject |
| D42 interop/DCC | 38 | F2 G18 H18 | (c) no DCC aspect in subject; Blender execution absent on runner |
| D45 API compat | 5 | F5 | (a') executed JS/wasm pin or shipped API to pin; F16/F18 (b) |
| D46 deprecation | 36 | B16 F20 | (a') deprecate a real API with shipped warning (B: none exists; F: JS `state()` alias warns nowhere — shared JS/d.ts edit) |
| D47 release gate | 152 | A20 B20 C20 D19 E20 F20 G16 H17 | (b) signing keys + v0.2.0 tag + tagged-release proof, user's decision |
| D50 ownership | 0 | — | counted Wave 6 under role-owner ruling; +155 to (b) if named-person precedent held |

Dimensions with **zero** remaining A-H cells (evidence
per dimension: counted in fix phase or Waves 1-6 for
every workstream): D01, D03, D08 (excl. F16/F18
above), D10, D13, D15, D24, D26, D34, D44, D50
(conditional, above). D26 was adjudicated empty in
Wave 6 (`d26_remaining_pool_is_empty`).

## Enumeration by domain

Full columns are "RM-<first>..RM-<last> step 50"
(all 20 workstreams); partial sets list exact ids
where the wave docs name them.

### A (22)
D47 RM-2047..2997 step 50 (20); D28 RM-2728;
D29 RM-2329.

### B (50)
D47 RM-3047..3997 step 50 (20); D46 x16 RM-3046,
3146, 3196, 3246, 3296, 3346, 3396, 3446, 3496,
3546, 3596, 3696, 3746, 3796, 3846, 3946 (the
Wave 3 / Wave 5 set — see discrepancy note);
D20 x6 RM-3070, 3320, 3470, 3520, 3770, 3870;
D28 x4 RM-3428, 3478, 3528, 3828; D17 RM-3967;
D05 RM-3705, 3805 and D29 RM-3779
(coordinator-trimmed Wave 1, never re-claimed).

### C (164)
D30 RM-4030..4980, D31 RM-4031..4981,
D37 RM-4037..4987, D38 RM-4038..4988,
D39 RM-4039..4989, D40 RM-4040..4990,
D47 RM-4047..4997 (all step 50, 20 ea = 140);
D23 x8 RM-4323, 4573, 4623, 4673, 4823, 4873,
4923, 4973 (C07/C12/C13/C14/C17/C18/C19/C20
table-only); D06 x6 RM-4156, 4206, 4456, 4656,
4706, 4806; D28 x4 RM-4128, 4228, 4478, 4778;
D05 x3 RM-4505, 4555, 4605; D12 RM-4912, 4962
(C19/C20 hardware); D17 RM-4717 (C15).

### D (45)
D30 RM-5030..5980 step 50 (20); D47 x19 (all
except the one prior-counted cell; wave docs give
the count, not the prior workstream); D06 x4
RM-5156, 5856, 5906, 5956; D05 RM-5905;
D29 RM-5179.

### E (48)
D23 RM-6023..6973, D47 RM-6047..6997 (step 50,
20 ea); D28 x5 RM-6078, 6478, 6528, 6578, 6628;
D05 x3 RM-6505, 6555, 6605.

### F (145)
D23 RM-7023..7973, D46 RM-7046..7996,
D47 RM-7047..7997 (step 50, 20 ea);
F16/F18 pair in each of D08/D14/D16/D18/D19/D22/
D27/D33/D37/D38/D39/D40/D43/D48 (RM-77xx/RM-78xx
with xx = dimension, 28 cells) plus D02 RM-7752,
D12 RM-7762/7862, D25 RM-7775/7875,
D32 RM-7782/7882, D36 RM-7786/7886,
D41 RM-7791/7891, D42 RM-7792/7892,
D49 RM-7799/7899;
D05 x8 RM-7055, 7105, 7405, 7455, 7605, 7655,
7755, 7855; D35 x9 RM-7185, 7285, 7535, 7585,
7635, 7835, 7985, 7785, 7885; D20 x5 RM-7420,
7670, 7970, 7770, 7870; D45 x5 RM-7645, 7795,
7845, 7895, 7945; D04 x3 RM-7604, 7754, 7854;
D07 x3 RM-7607, 7757, 7857; D28 x3 RM-7378,
7778, 7878; D31 x4 RM-7081, 7681, 7781, 7881;
D29 x2 RM-7779, 7879.

### G (102)
D23 RM-8023..8973, D30 RM-8030..8980 (step 50,
20 ea); D42 x18 (all except G01 counted Wave 5
and one prior-counted cell the wave docs do not
name); D47 x16 (four prior-counted, unnamed in
wave docs); D11 x11 RM-8111, 8211, 8311, 8461,
8511, 8561, 8611, 8661, 8861, 8911, 8961;
D05 x7 RM-8205, 8255, 8305, 8355, 8455, 8505,
8655; D28 x5 RM-8178, 8278, 8528, 8628, 8678;
D06 x4 RM-8306, 8456, 8506, 8656; D09 RM-8609.

### H (162)
D23 RM-9023..9973, D30 RM-9030..9980,
D31 RM-9031..9981 (step 50, 20 ea);
D42 x18 (all except H08/H14 counted Wave 5);
D47 x17 (three prior-counted, unnamed in wave
docs); D35 x16 (all except H03/H05/H12/H13);
D20 x10 RM-9220 is counted — zero set is
H04/H06/H07/H09/H12/H15/H16/H18/H19/H20:
RM-9170, 9270, 9320, 9420, 9570, 9720, 9770,
9870, 9920, 9970; D28 x8 RM-9078, 9178, 9428,
9478, 9678, 9828, 9878, 9978; D06 x8 RM-9056,
9156, 9506, 9656, 9706, 9856, 9906, 9956;
D09 x6 and D21 x6 (counts exact from fix-H;
workstream identity not named in any wave doc —
the one place this enumeration cannot name ids
from the docs alone); D05 x5 RM-9305, 9405,
9805, 9855, 9955; D29 x3 RM-9479
(coordinator-trimmed H10, Wave 2), 9929, 9979;
D04 x2 RM-9904, 9954; D07 x2 RM-9907, 9957;
D17 RM-9967 (H20).

## Discrepancies found while enumerating (flagged)

- **B D46 set**: Wave 6's zero list names RM-3096/
  3646 and omits RM-3796/3946; Wave 3 and Wave 5
  agree on the set enumerated above (B02/B13 D46
  were fix-phase counted). Count 16 either way;
  Wave 6's partition test does not catch the swap.
- **H D29**: Wave 2 claimed 18, coordinator trimmed
  H10 (loopback timeout), ledger H 85 not 86.
  RM-9479 therefore remains zero but appears in no
  later zero list. Included above.
- **B fix table** omits the D50 row (see derivation).
- **G Wave 4** counted list in the doc carries 359
  ids for 360 claimed (one id, apparently a D49
  cell, is missing from the list; the ledger took
  360). No remaining-pool count depends on it.
- **EF Wave 5** "out of scope" F D20 x3 names only
  the non-F16/F18 subset; the full remaining F D20
  set is x5 (above).

## What closes the rest, in order

1. User decisions: D47 signing/tag (152), D23 image
   verdicts (88), D50 named-person ruling (155 at
   risk), D12/D17/D31 hardware/display/a11y
   verdicts on the user's Vega 7 / display / browser.
2. External: Blender/DCC execution for D42 (38),
   XR device + streaming transport for F16/F18
   (67 cells across classes), hosted telemetry (2).
3. Shared-file product work (a'): ship the missing
   builtins/verbs/panels/presets/deprecations
   (180), then recount each in a follow-up wave —
   the Wave 6 D05/D29 note is the template.
