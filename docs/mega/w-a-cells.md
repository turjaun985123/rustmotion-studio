# WRITE-ONLY phase writer A — written cells (domain A, RM-2001..3000)

Branch `mega/w-a` off main `84f89c2` (2,917/10,000 counted). User order
2026-12-14: "No ci untill write 10000 major" — WRITE ONLY. Every cell
below is **WRITTEN, NOT VERIFIED**: implementation + per-cell test +
this doc exist in new files only (`crates/rm-session/src/write_a_*.rs`),
unwired from `lib.rs`; no CI ran, no local build/test ran, and the
ledger must not count any of these cells until an integrator wires
`write_a_common` + `write_a_01_05`/`06_10`/`11_15`/`16_20` into
`crates/rm-session/src/lib.rs` (in that order) and CI judges them.

Scope: the 328 cells Phase H (`mega/h-a`, `docs/mega/h-a-cells.md`)
left missing, plus D50 ownership/runbook for all 20 workstreams
(outside Phase H's 40-dimension slice) = **348 written cells**.
Prior-counted (252) and Phase H claimed (220) cells were read and
deliberately not rewritten. D01-D07/D09/D10 were already counted in
earlier phases and are not rewritten here either.

Method: `write_a_common.rs` holds real bounded deterministic engines
for the 26 cross-cutting dimensions involved (memory, capability,
audit chain, a11y/l10n, undo journal, semantic diff/merge, migration,
template, CLI parser, web tier/fallback, distributed chunk/lease/
verify, bounded cache/streaming, low-resource scaling, quality tiers,
opt-in telemetry spool, cost cap, approval gate, CAS concurrency,
plugin hook boundary, DCC envelope with loss report, asset relink,
privacy sweep, API compat, deprecation window, release gate,
runbook/escalation). External surfaces (web/distributed/telemetry/
DCC/release) are local-first host/spool/envelope models: no network,
no wall clock, explicit degradation/loss, fail-closed gates. Each
workstream file builds its subject from the real `agent_*` types and
validators for that workstream and pins workstream-specific profile
values (CLI verb, web degradation, DCC target/losses, telemetry
allowlist, quality metric/threshold, runbook, ...) in one test per
cell, named `aXX_dYY_rmNNNN`. The common file alone evidences no cell.

## Written cells per workstream (explicit count)

| WS | Range | Written dimensions | RM cells | WRITTEN count |
| --- | --- | --- | --- | ---: |
| A01 Agent skill routing and discovery | RM-2001–2050 | D13 D30 D32 D33 D35 D36 D37 D42 D43 D44 D47 D50 | 2013, 2030, 2032, 2033, 2035, 2036, 2037, 2042, 2043, 2044, 2047, 2050 | 12 |
| A02 Natural-language production intent | RM-2051–2100 | D19 D20 D28 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D43 D46 D47 D50 | 2069, 2070, 2078, 2080, 2082, 2083, 2084, 2085, 2086, 2087, 2088, 2090, 2091, 2092, 2093, 2096, 2097, 2100 | 18 |
| A03 Agent planning and decomposition | RM-2101–2150 | D19 D20 D30 D32 D33 D35 D36 D42 D43 D46 D47 D50 | 2119, 2120, 2130, 2132, 2133, 2135, 2136, 2142, 2143, 2146, 2147, 2150 | 12 |
| A04 Typed command synthesis | RM-2151–2200 | D17 D19 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D42 D45 D46 D47 D50 | 2167, 2169, 2170, 2178, 2179, 2180, 2182, 2183, 2184, 2185, 2186, 2187, 2188, 2190, 2192, 2195, 2196, 2197, 2200 | 19 |
| A05 RMScript generation and repair | RM-2201–2250 | D13 D20 D30 D32 D33 D34 D35 D36 D37 D38 D40 D42 D43 D46 D47 D50 | 2213, 2220, 2230, 2232, 2233, 2234, 2235, 2236, 2237, 2238, 2240, 2242, 2243, 2246, 2247, 2250 | 16 |
| A06 Visual grounding and reference analysis | RM-2251–2300 | D13 D18 D19 D20 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D44 D45 D46 D47 D50 | 2263, 2268, 2269, 2270, 2279, 2280, 2282, 2283, 2284, 2285, 2286, 2287, 2288, 2290, 2291, 2292, 2294, 2295, 2296, 2297, 2300 | 21 |
| A07 Scene inspection and reasoning | RM-2301–2350 | D13 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D44 D45 D46 D47 D50 | 2313, 2318, 2320, 2328, 2329, 2330, 2332, 2333, 2334, 2335, 2336, 2337, 2338, 2340, 2341, 2342, 2344, 2345, 2346, 2347, 2350 | 21 |
| A08 Rig and animation reasoning | RM-2351–2400 | D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D43 D44 D45 D46 D47 D50 | 2368, 2370, 2378, 2379, 2380, 2382, 2383, 2384, 2385, 2386, 2387, 2388, 2390, 2391, 2393, 2394, 2395, 2396, 2397, 2400 | 20 |
| A09 Preview critique and iteration | RM-2401–2450 | D13 D15 D18 D20 D29 D30 D32 D33 D34 D36 D40 D41 D42 D45 D46 D47 D50 | 2413, 2415, 2418, 2420, 2429, 2430, 2432, 2433, 2434, 2436, 2440, 2441, 2442, 2445, 2446, 2447, 2450 | 17 |
| A10 Multi-agent coordination | RM-2451–2500 | D20 D28 D29 D30 D32 D35 D36 D38 D41 D42 D43 D45 D46 D47 D50 | 2470, 2478, 2479, 2480, 2482, 2485, 2486, 2488, 2491, 2492, 2493, 2495, 2496, 2497, 2500 | 15 |
| A11 Agent memory and session continuity | RM-2501–2550 | D17 D19 D28 D29 D30 D32 D35 D36 D38 D41 D42 D43 D45 D46 D47 D50 | 2517, 2519, 2528, 2529, 2530, 2532, 2535, 2536, 2538, 2541, 2542, 2543, 2545, 2546, 2547, 2550 | 16 |
| A12 Human approval and intervention | RM-2551–2600 | D13 D20 D28 D29 D30 D32 D33 D34 D36 D41 D42 D43 D45 D46 D47 D50 | 2563, 2570, 2578, 2579, 2580, 2582, 2583, 2584, 2586, 2591, 2592, 2593, 2595, 2596, 2597, 2600 | 16 |
| A13 Agent safety and prompt-injection defense | RM-2601–2650 | D19 D20 D28 D30 D32 D34 D36 D37 D41 D42 D43 D46 D47 D50 | 2619, 2620, 2628, 2630, 2632, 2634, 2636, 2637, 2641, 2642, 2643, 2646, 2647, 2650 | 14 |
| A14 Agent evaluation and benchmarks | RM-2651–2700 | D13 D14 D17 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D38 D40 D41 D42 D43 D44 D45 D46 D47 D50 | 2663, 2664, 2667, 2668, 2670, 2678, 2679, 2680, 2682, 2683, 2684, 2685, 2686, 2688, 2690, 2691, 2692, 2693, 2694, 2695, 2696, 2697, 2700 | 23 |
| A15 Agent tool observability | RM-2701–2750 | D13 D17 D18 D20 D28 D29 D30 D32 D33 D34 D35 D36 D40 D41 D42 D43 D45 D46 D47 D50 | 2713, 2717, 2718, 2720, 2728, 2729, 2730, 2732, 2733, 2734, 2735, 2736, 2740, 2741, 2742, 2743, 2745, 2746, 2747, 2750 | 20 |
| A16 Autonomous QA and regression triage | RM-2751–2800 | D13 D18 D19 D20 D28 D29 D30 D32 D33 D34 D35 D36 D37 D40 D41 D42 D43 D45 D46 D47 D50 | 2763, 2768, 2769, 2770, 2778, 2779, 2780, 2782, 2783, 2784, 2785, 2786, 2787, 2790, 2791, 2792, 2793, 2795, 2796, 2797, 2800 | 21 |
| A17 Agent-driven asset research and licensing | RM-2801–2850 | D13 D18 D19 D20 D28 D29 D30 D32 D33 D34 D36 D37 D38 D40 D41 D45 D46 D47 D50 | 2813, 2818, 2819, 2820, 2828, 2829, 2830, 2832, 2833, 2834, 2836, 2837, 2838, 2840, 2841, 2845, 2846, 2847, 2850 | 19 |
| A18 Agent-driven production scheduling | RM-2851–2900 | D20 D29 D30 D32 D33 D34 D35 D36 D41 D42 D43 D45 D46 D47 D50 | 2870, 2879, 2880, 2882, 2883, 2884, 2885, 2886, 2891, 2892, 2893, 2895, 2896, 2897, 2900 | 15 |
| A19 Agent handoff and documentation | RM-2901–2950 | D13 D20 D29 D30 D32 D33 D34 D35 D36 D37 D38 D40 D41 D42 D45 D46 D47 D50 | 2913, 2920, 2929, 2930, 2932, 2933, 2934, 2935, 2936, 2937, 2938, 2940, 2941, 2942, 2945, 2946, 2947, 2950 | 18 |
| A20 Agent marketplace and skill packaging | RM-2951–3000 | D13 D17 D29 D30 D32 D33 D36 D37 D38 D40 D42 D45 D46 D47 D50 | 2963, 2967, 2979, 2980, 2982, 2983, 2986, 2987, 2988, 2990, 2992, 2995, 2996, 2997, 3000 | 15 |

**Total WRITTEN in this branch: 348 cells** (328 Phase H missing + 20 D50), written not verified.

## Remaining unwritten in domain A

None of RM-2001..3000 is left without written code after this branch
is combined with prior-counted, Phase H claimed, and earlier-phase
D01-D07/D09/D10 cells — but *written* is not *counted*: Phase H's 220
and this branch's 348 both still need wiring + CI + ledger audit,
and any cell the integrator judges too mechanical must be downgraded
rather than counted. Real transports (browser host, distributed
workers, telemetry sender, DCC tools, release pipeline) remain
host-adapter work on top of the local-first models written here.
