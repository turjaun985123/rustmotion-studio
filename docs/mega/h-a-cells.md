# Phase H writer 1 — Claimed cells, domain A real proof (D08, D11–D49)

Branch `mega/h-a` off main `84f89c2` (2,917/10,000). Evidence:
`docs/mega/h-a-evidence.md`; proofs: `crates/rm-session/src/proof_a_common.rs`,
`proof_a_01_05.rs`, `proof_a_06_10.rs`, `proof_a_11_15.rs`,
`proof_a_16_20.rs`, partition validator `proof_a_validate.rs` (new files
only, unwired; integrator declares the `proof_a_*` modules in
`crates/rm-session/src/lib.rs`, CI judges, only then may the ledger
promote cells). No local builds/tests were run (workspace law).

This replaces the Phase G generic seeded envelope for domain A, which
the Phase G audit counted as zero (851 A+B cells claimed, 0 counted):
every claim below is backed by a test executing the actual `agent_*`
types/validators/commands for that workstream on a workstream-specific
fixture, with pinned golden values. Cells Phase G claimed but the
audit zeroed are re-claimable here only where the real proof exists;
the rest stay missing, explicitly.

## Partition (20 workstreams × 40 dims = 800 cells)

- Prior-counted in slice (Phase B/E/F, never re-claimed): **252**
- **Newly claimed here: 220 cells**
- Missing / not claimed: **328**
- Never claimed here: D30 (no web surface), D32 (no distributed
  dispatch), D36 (no telemetry transport), D42 (no DCC exchange),
  D47 (no release-gate proof) — for every workstream.

| WS | Range | Prior-counted dims | New claimed dimensions | RM cells | Count | Missing dims |
| --- | --- | --- | --- | --- | ---: | --- |
| A01 Agent skill routing and discovery | RM-2001–2050 | D11 D14 D15 D16 D17 D20 D21 D22 D25 D26 D27 D28 D31 D41 D45 D46 D48 | D08 D12 D18 D19 D23 D24 D29 D34 D38 D39 D40 D49 | 2008, 2012, 2018, 2019, 2023, 2024, 2029, 2034, 2038, 2039, 2040, 2049 | 12 | D13 D30 D32 D33 D35 D36 D37 D42 D43 D44 D47 |
| A02 Natural-language production intent | RM-2051–2100 | D11 D13 D15 D16 D17 D21 D22 D25 D26 D27 D31 D48 | D08 D12 D14 D18 D23 D24 D29 D39 D44 D45 D49 | 2058, 2062, 2064, 2068, 2073, 2074, 2079, 2089, 2094, 2095, 2099 | 11 | D19 D20 D28 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D43 D46 D47 |
| A03 Agent planning and decomposition | RM-2101–2150 | D11 D13 D14 D15 D16 D18 D21 D22 D25 D26 D27 D28 D31 D37 D38 D40 D48 | D08 D12 D17 D23 D24 D29 D34 D39 D41 D44 D45 D49 | 2108, 2112, 2117, 2123, 2124, 2129, 2134, 2139, 2141, 2144, 2145, 2149 | 12 | D19 D20 D30 D32 D33 D35 D36 D42 D43 D46 D47 |
| A04 Typed command synthesis | RM-2151–2200 | D11 D13 D14 D15 D16 D18 D21 D22 D24 D25 D26 D27 D31 | D08 D12 D23 D39 D41 D43 D44 D48 D49 | 2158, 2162, 2173, 2189, 2191, 2193, 2194, 2198, 2199 | 9 | D17 D19 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D42 D45 D46 D47 |
| A05 RMScript generation and repair | RM-2201–2250 | D11 D12 D14 D17 D21 D22 D24 D25 D26 D27 D31 | D08 D15 D16 D18 D19 D23 D28 D29 D39 D41 D44 D45 D48 D49 | 2208, 2215, 2216, 2218, 2219, 2223, 2228, 2229, 2239, 2241, 2244, 2245, 2248, 2249 | 14 | D13 D20 D30 D32 D33 D34 D35 D36 D37 D38 D40 D42 D43 D46 D47 |
| A06 Visual grounding and reference analysis | RM-2251–2300 | D11 D15 D16 D21 D24 D25 D26 | D08 D12 D14 D17 D22 D23 D27 D28 D31 D39 D43 D48 D49 | 2258, 2262, 2264, 2267, 2272, 2273, 2277, 2278, 2281, 2289, 2293, 2298, 2299 | 13 | D13 D18 D19 D20 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D44 D45 D46 D47 |
| A07 Scene inspection and reasoning | RM-2301–2350 | D11 D14 D16 D19 D21 D22 D25 D26 D27 D31 | D08 D12 D15 D17 D23 D24 D39 D43 D48 D49 | 2308, 2312, 2315, 2317, 2323, 2324, 2339, 2343, 2348, 2349 | 10 | D13 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D44 D45 D46 D47 |
| A08 Rig and animation reasoning | RM-2351–2400 | D11 D14 D16 D21 D22 D25 D26 D27 D31 D42 | D08 D12 D13 D15 D17 D19 D23 D24 D39 D48 D49 | 2358, 2362, 2363, 2365, 2367, 2369, 2373, 2374, 2389, 2398, 2399 | 11 | D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D43 D44 D45 D46 D47 |
| A09 Preview critique and iteration | RM-2401–2450 | D11 D12 D14 D16 D21 D22 D23 D24 D25 D26 D27 D31 D35 D37 D49 | D08 D17 D19 D28 D38 D39 D43 D44 D48 | 2408, 2417, 2419, 2428, 2438, 2439, 2443, 2444, 2448 | 9 | D13 D15 D18 D20 D29 D30 D32 D33 D34 D36 D40 D41 D42 D45 D46 D47 |
| A10 Multi-agent coordination | RM-2451–2500 | D11 D13 D14 D15 D16 D19 D21 D22 D25 D26 D27 D31 D33 D40 | D08 D12 D17 D18 D23 D24 D34 D37 D39 D44 D48 D49 | 2458, 2462, 2467, 2468, 2473, 2474, 2484, 2487, 2489, 2494, 2498, 2499 | 12 | D20 D28 D29 D30 D32 D35 D36 D38 D41 D42 D43 D45 D46 D47 |
| A11 Agent memory and session continuity | RM-2501–2550 | D11 D13 D18 D20 D21 D25 D26 D33 D34 D39 D44 | D08 D12 D14 D15 D16 D22 D23 D24 D27 D31 D37 D40 D48 D49 | 2508, 2512, 2514, 2515, 2516, 2522, 2523, 2524, 2527, 2531, 2537, 2540, 2548, 2549 | 14 | D17 D19 D28 D29 D30 D32 D35 D36 D38 D41 D42 D43 D45 D46 D47 |
| A12 Human approval and intervention | RM-2551–2600 | D11 D14 D15 D16 D18 D19 D21 D22 D25 D26 D27 D31 D37 D38 D39 D40 | D08 D12 D17 D23 D24 D35 D44 D48 D49 | 2558, 2562, 2567, 2573, 2574, 2585, 2594, 2598, 2599 | 9 | D13 D20 D28 D29 D30 D32 D33 D34 D36 D41 D42 D43 D45 D46 D47 |
| A13 Agent safety and prompt-injection defense | RM-2601–2650 | D11 D13 D14 D15 D16 D17 D21 D22 D24 D25 D26 D27 D31 D44 D48 | D08 D12 D18 D23 D29 D33 D35 D38 D39 D40 D45 D49 | 2608, 2612, 2618, 2623, 2629, 2633, 2635, 2638, 2639, 2640, 2645, 2649 | 12 | D19 D20 D28 D30 D32 D34 D36 D37 D41 D42 D43 D46 D47 |
| A14 Agent evaluation and benchmarks | RM-2651–2700 | D11 D15 D16 D19 D21 D24 D25 D26 D49 | D08 D12 D22 D23 D27 D31 D37 D39 D48 | 2658, 2662, 2672, 2673, 2677, 2681, 2687, 2689, 2698 | 9 | D13 D14 D17 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D38 D40 D41 D42 D43 D44 D45 D46 D47 |
| A15 Agent tool observability | RM-2701–2750 | D11 D12 D14 D15 D16 D21 D22 D24 D25 D26 D27 D31 D44 | D08 D19 D23 D37 D38 D39 D48 D49 | 2708, 2719, 2723, 2737, 2738, 2739, 2748, 2749 | 8 | D13 D17 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D40 D41 D42 D43 D45 D46 D47 |
| A16 Autonomous QA and regression triage | RM-2751–2800 | D11 D14 D16 D21 D22 D24 D25 D26 D27 D31 D49 | D08 D12 D15 D17 D23 D38 D39 D44 D48 | 2758, 2762, 2765, 2767, 2773, 2788, 2789, 2794, 2798 | 9 | D13 D18 D19 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D40 D41 D42 D43 D45 D46 D47 |
| A17 Agent-driven asset research and licensing | RM-2801–2850 | D08 D11 D14 D15 D16 D21 D22 D25 D26 D31 D42 D43 | D12 D17 D23 D24 D27 D35 D39 D44 D48 D49 | 2812, 2817, 2823, 2824, 2827, 2835, 2839, 2844, 2848, 2849 | 10 | D13 D18 D19 D20 D28 D29 D30 D32 D33 D34 D36 D37 D38 D40 D41 D45 D46 D47 |
| A18 Agent-driven production scheduling | RM-2851–2900 | D11 D12 D13 D14 D15 D16 D18 D21 D22 D25 D26 D27 D28 D31 D37 D38 D40 | D08 D17 D19 D23 D24 D39 D44 D48 D49 | 2858, 2867, 2869, 2873, 2874, 2889, 2894, 2898, 2899 | 9 | D20 D29 D30 D32 D33 D34 D35 D36 D41 D42 D43 D45 D46 D47 |
| A19 Agent handoff and documentation | RM-2901–2950 | D11 D15 D16 D19 D21 D25 D26 | D08 D12 D14 D17 D18 D22 D23 D24 D27 D28 D31 D39 D43 D44 D48 D49 | 2908, 2912, 2914, 2917, 2918, 2922, 2923, 2924, 2927, 2928, 2931, 2939, 2943, 2944, 2948, 2949 | 16 | D13 D20 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D45 D46 D47 |
| A20 Agent marketplace and skill packaging | RM-2951–3000 | D08 D11 D14 D15 D18 D20 D21 D22 D25 D26 D27 D28 D31 D41 D43 | D12 D16 D19 D23 D24 D34 D35 D39 D44 D48 D49 | 2962, 2966, 2969, 2973, 2974, 2984, 2985, 2989, 2994, 2998, 2999 | 11 | D13 D17 D29 D30 D32 D33 D36 D37 D38 D40 D42 D45 D46 D47 |

## Counting honesty

- D12 is a wall-clock budget assertion over a scaled real input
  (hundreds–thousands of executions of the workstream function),
  with budgets orders of magnitude above expected cost; it is not
  a hardware/GPU benchmark and claims no frame-time number.
- D08/D39/D49 share serde/digest mechanics (`proof_a_common.rs`) but
  each claim runs on that workstream's real type, re-validates with
  that workstream's own validator after restore, and pins that
  workstream's verdict fields in the manifest. The integrator may
  still downgrade any of these it judges too mechanical.
- D22/D31 claims are native in-process integration between real
  `agent_*` modules / session commands, not a live editor/GPU session.
- D27 claims are worked examples executed end to end in the test and
  narrated in the evidence doc, not separate tutorial pages.
- Everything not listed as claimed is missing, including dimensions
  Phase G claimed generically (e.g. most D20/D26-adjacent, D33, D35,
  D41, D43, D45, D46 cells) where no genuine per-workstream proof
  was written in this phase.
