# Phase E writer 1 — Claimed cells, domains A+B evidence (D01/D02/D03/D09/D10/D26/D27/D50)

Branch `mega/e-ab` off main `0487a33` (1,581/10,000). Evidence:
`docs/mega/e-ab-evidence.md`; validators:
`crates/rm-session/src/evidence_ab_catalog.rs` + `evidence_ab_validate.rs`
(new files only, unwired; integrator declares modules, CI judges).
Prior Phase B claims (agent 183 + script 92) are excluded — no double count.
Deep-pack canonical cells are not used as proof (Phase D audit).

## Claimed here (new, pending wiring + CI): 165 cells

| WS | Range | New claimed dimensions | RM cells | Count |
| --- | --- | --- | --- | ---: |
| A01 Agent skill routing and discovery | RM-2001–2050 | D27 D50 | 2027, 2050 | 2 |
| A02 Natural-language production intent | RM-2051–2100 | D27 D50 | 2077, 2100 | 2 |
| A03 Agent planning and decomposition | RM-2101–2150 | D27 D50 | 2127, 2150 | 2 |
| A04 Typed command synthesis | RM-2151–2200 | D03 D27 D50 | 2153, 2177, 2200 | 3 |
| A05 RMScript generation and repair | RM-2201–2250 | D03 D27 D50 | 2203, 2227, 2250 | 3 |
| A06 Visual grounding and reference analysis | RM-2251–2300 | D09 D50 | 2259, 2300 | 2 |
| A07 Scene inspection and reasoning | RM-2301–2350 | D27 D50 | 2327, 2350 | 2 |
| A08 Rig and animation reasoning | RM-2351–2400 | D03 D27 D50 | 2353, 2377, 2400 | 3 |
| A09 Preview critique and iteration | RM-2401–2450 | D27 D50 | 2427, 2450 | 2 |
| A10 Multi-agent coordination | RM-2451–2500 | D03 D09 D10 D27 D50 | 2453, 2459, 2460, 2477, 2500 | 5 |
| A11 Agent memory and session continuity | RM-2501–2550 | D03 D50 | 2503, 2550 | 2 |
| A12 Human approval and intervention | RM-2551–2600 | D03 D27 D50 | 2553, 2577, 2600 | 3 |
| A13 Agent safety and prompt-injection defense | RM-2601–2650 | D03 D27 D50 | 2603, 2627, 2650 | 3 |
| A14 Agent evaluation and benchmarks | RM-2651–2700 | D03 D09 D50 | 2653, 2659, 2700 | 3 |
| A15 Agent tool observability | RM-2701–2750 | D03 D09 D27 D50 | 2703, 2709, 2727, 2750 | 4 |
| A16 Autonomous QA and regression triage | RM-2751–2800 | D27 D50 | 2777, 2800 | 2 |
| A17 Agent-driven asset research and licensing | RM-2801–2850 | D03 D27 D50 | 2803, 2827, 2850 | 3 |
| A18 Agent-driven production scheduling | RM-2851–2900 | D03 D27 D50 | 2853, 2877, 2900 | 3 |
| A19 Agent handoff and documentation | RM-2901–2950 | D09 D50 | 2909, 2950 | 2 |
| A20 Agent marketplace and skill packaging | RM-2951–3000 | D27 D50 | 2977, 3000 | 2 |
| B01 Language grammar | RM-3001–3050 | D03 D09 D27 D50 | 3003, 3009, 3027, 3050 | 4 |
| B02 Type system | RM-3051–3100 | D01 D26 D27 D50 | 3051, 3076, 3077, 3100 | 4 |
| B03 Standard library | RM-3101–3150 | D01 D03 D09 D27 D50 | 3101, 3103, 3109, 3127, 3150 | 5 |
| B04 Scene API | RM-3151–3200 | D01 D02 D10 D26 D27 D50 | 3151, 3152, 3160, 3176, 3177, 3200 | 6 |
| B05 Animation API | RM-3201–3250 | D01 D03 D09 D26 D27 D50 | 3201, 3203, 3209, 3226, 3227, 3250 | 6 |
| B06 Rigging API | RM-3251–3300 | D01 D03 D26 D27 D50 | 3251, 3253, 3276, 3277, 3300 | 5 |
| B07 Asset API | RM-3301–3350 | D01 D02 D10 D26 D27 D50 | 3301, 3302, 3310, 3326, 3327, 3350 | 6 |
| B08 UI and editor API | RM-3351–3400 | D01 D02 D03 D09 D26 D50 | 3351, 3352, 3353, 3359, 3376, 3400 | 6 |
| B09 Reactive state | RM-3401–3450 | D01 D03 D09 D26 D50 | 3401, 3403, 3409, 3426, 3450 | 5 |
| B10 Event system | RM-3451–3500 | D01 D03 D09 D26 D27 D50 | 3451, 3453, 3459, 3476, 3477, 3500 | 6 |
| B11 Deterministic scheduler | RM-3501–3550 | D01 D03 D09 D26 D27 D50 | 3501, 3503, 3509, 3526, 3527, 3550 | 6 |
| B12 Sandbox and capabilities | RM-3551–3600 | D01 D02 D03 D10 D26 D27 D50 | 3551, 3552, 3553, 3560, 3576, 3577, 3600 | 7 |
| B13 Package manager | RM-3601–3650 | D01 D02 D09 D26 D27 D50 | 3601, 3602, 3609, 3626, 3627, 3650 | 6 |
| B14 Compiler optimization | RM-3651–3700 | D01 D09 D26 D27 D50 | 3651, 3659, 3676, 3677, 3700 | 5 |
| B15 VM performance | RM-3701–3750 | D01 D09 D26 D27 D50 | 3701, 3709, 3726, 3727, 3750 | 5 |
| B16 Debugger | RM-3751–3800 | D01 D02 D03 D09 D26 D27 D50 | 3751, 3752, 3753, 3759, 3776, 3777, 3800 | 7 |
| B17 Profiler | RM-3801–3850 | D01 D09 D26 D27 D50 | 3801, 3809, 3826, 3827, 3850 | 5 |
| B18 Language server | RM-3851–3900 | D01 D03 D09 D27 D50 | 3851, 3853, 3859, 3877, 3900 | 5 |
| B19 Testing framework | RM-3901–3950 | D01 D03 D09 D26 D27 D50 | 3901, 3903, 3909, 3926, 3927, 3950 | 6 |
| B20 Language evolution and compatibility | RM-3951–4000 | D01 D02 D03 D09 D26 D27 D50 | 3951, 3952, 3953, 3959, 3976, 3977, 4000 | 7 |

Per-dimension new claims: D01 19, D02 7, D03 24, D09 20, D10 4, D26 17, D27 34, D50 40. Total 165.
Target space here: 40 workstreams × 8 dimensions = 320 cells; prior-counted in
this slice: 114; newly claimed: 165; missing/not claimed: 41.

## Not claimed (honest list)

- A02: D03 — see MISSING notes in evidence doc.
- A06: D03, D10, D27 — see MISSING notes in evidence doc.
- A09: D03, D10 — see MISSING notes in evidence doc.
- A11: D27 — see MISSING notes in evidence doc.
- A14: D10, D27 — see MISSING notes in evidence doc.
- A15: D10 — see MISSING notes in evidence doc.
- A16: D03, D10 — see MISSING notes in evidence doc.
- A17: D10 — see MISSING notes in evidence doc.
- A18: D10 — see MISSING notes in evidence doc.
- A19: D03, D10, D27 — see MISSING notes in evidence doc.
- B03: D10 — see MISSING notes in evidence doc.
- B05: D10 — see MISSING notes in evidence doc.
- B06: D10 — see MISSING notes in evidence doc.
- B08: D10, D27 — see MISSING notes in evidence doc.
- B09: D10, D27 — see MISSING notes in evidence doc.
- B10: D10 — see MISSING notes in evidence doc.
- B11: D10 — see MISSING notes in evidence doc.
- B13: D10 — see MISSING notes in evidence doc.
- B14: D02, D03, D10 — see MISSING notes in evidence doc.
- B15: D02, D03, D10 — see MISSING notes in evidence doc.
- B16: D10 — see MISSING notes in evidence doc.
- B17: D02, D03, D10 — see MISSING notes in evidence doc.
- B18: D02 — see MISSING notes in evidence doc.
- B19: D02, D10 — see MISSING notes in evidence doc.
- B20: D10 — see MISSING notes in evidence doc.

Recurring blockers: D03 where identity is a string without reference validation
(A02/A06/A09/A16/A19/B14/B15/B17); D10 where errors are problem strings without
a stable code/hint/retryability catalog (most B pack models, A06/A09/A14–A19);
D02 where the pack model carries no version (B14/B15/B17/B18/B19); D27 where no
runnable host surface exists yet (A06/A11/A14/A19/B08/B09). D50 owner is a named
role + code path with the repo support/escalation path, not a named person —
integrator may downgrade D50 if a person is required.

## Integrator wiring

1. `crates/rm-session/src/lib.rs`: `pub mod evidence_ab_catalog; pub mod evidence_ab_validate;`
2. CI fix rounds (fmt/clippy/tests); validators must pass against the live
   `COMMAND_REGISTRY`, `all_builtin_names()`, `ERROR_CODES`, diagnostic catalog.
3. Ledger promotion only for cells above, only on CI green; remaining dimensions
   D04–D08/D11–D25/D28–D49 and the missing cells above stay open.
