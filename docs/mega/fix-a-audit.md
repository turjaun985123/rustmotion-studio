# Domain A fix-phase audit — Agentic Studio RM-2001..3000

Branch `fix/domain-a` (from `origin/main` 84f89c2, counted
2,917/10,000), merging `origin/mega/w-a` (8ee0ead, 348 written
cells) and `origin/mega/h-a` (a3ab937, 220 claimed cells).
Wiring: `proof_a_common`, `proof_a_01_05`, `proof_a_06_10`,
`proof_a_11_15`, `proof_a_16_20`, `proof_a_validate`,
`write_a_common`, `write_a_01_05`, `write_a_06_10`,
`write_a_11_15`, `write_a_16_20` declared in
`crates/rm-session/src/lib.rs`, plus `domain_a_registry`
(reachable profiles/subjects/partition surface; no invented
CLI/web/distributed/telemetry/DCC/release surface).
`PROGRAM_STATUS.md` ledger total is NOT edited here; the
coordinator promotes cells from this audit after CI green.

## Partition / overlaps resolved

- Slice D08 + D11–D49 = 20 × 40 = 800 cells: prior-counted
  252 (Phase B/E/F, per `docs/mega/h-a-cells.md`) + Phase H
  claimed 220 + Phase H missing 328 = 800 exactly.
  `proof_a_validate` enforces this partition in CI.
- w-a written 348 = the 328 Phase H missing + D50 ×20.
  h-a claimed and w-a written RM sets are disjoint
  (verified mechanically: intersection empty), and neither
  re-claims the 252 prior-counted cells.
- D01–D07/D09/D10 were counted in earlier phases and are
  not re-claimed or re-counted here. D50 is the only
  dimension outside the 800-cell slice in this audit.
- Candidate pool for newly-countable cells: 220 + 348 = 568.

## Counting rule (Phase G precedent)

Generic seeded envelope / profile-pin-only evidence counts
zero. A cell counts only where a real per-workstream type,
validator, command, or dimension engine operating on a
subject derived from that workstream's real `agent_*`
fixture is executed by a CI test. External-surface
dimensions count zero unless the real surface executes:
no browser (D30), no worker dispatch (D32), no telemetry
transport (D36), no DCC tool exchange (D42), no release
pipeline (D47), no named owner (D50). Invented-surface
evidence also counts zero: unshipped CLI verbs (w-a D29),
invented API names (w-a D45), invented deprecated subject
(w-a D46), invented template/hook names (w-a D28/D41),
unmounted label packs (w-a D17), generic migration with
no real old fixture (w-a D20). Downgraded cells are
partial/written, not deleted: the code stays wired and
CI-tested as infrastructure and can be re-audited when
the real surface is adopted.

## Per-dimension audited table

| Dimension | h-a claimed | h-a counted | w-a written | w-a counted | Newly countable | Reason where downgraded |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| D08 Import/export | 18 | 18 | 0 | 0 | 18 | Real per-workstream type/engine executed in CI test; counted. |
| D12 Performance | 16 | 16 | 0 | 0 | 16 | Real per-workstream type/engine executed in CI test; counted. |
| D13 Memory | 1 | 1 | 12 | 12 | 13 | Real per-workstream type/engine executed in CI test; counted. |
| D14 Security/capability | 4 | 4 | 1 | 1 | 5 | Real per-workstream type/engine executed in CI test; counted. |
| D15 Audit/provenance | 5 | 5 | 1 | 1 | 6 | Real per-workstream type/engine executed in CI test; counted. |
| D16 Observability | 3 | 3 | 0 | 0 | 3 | Real per-workstream type/engine executed in CI test; counted. |
| D17 A11y/localization | 11 | 1 | 5 | 0 | 1 | h-a: only A09 subtitle-contrast gate counts; Bangla-preservation elsewhere and w-a label packs (unmounted) count zero — Phase F D17 precedent. |
| D18 Undo/recovery | 6 | 6 | 8 | 8 | 14 | Real per-workstream type/engine executed in CI test; counted. |
| D19 Collaboration/diff | 7 | 7 | 8 | 8 | 15 | Real per-workstream type/engine executed in CI test; counted. |
| D20 Versioning/migration | 0 | 0 | 17 | 0 | 0 | w-a migration is a generic v1→v2 record rewrite with no real old-version fixture from the product; Phase G C+D D20 precedent. |
| D22 Integration tests | 4 | 4 | 0 | 0 | 4 | Real per-workstream type/engine executed in CI test; counted. |
| D23 Golden fixtures | 19 | 19 | 0 | 0 | 19 | Real per-workstream type/engine executed in CI test; counted. |
| D24 Fuzz/property | 12 | 12 | 0 | 0 | 12 | Real per-workstream type/engine executed in CI test; counted. |
| D27 Tutorial | 5 | 0 | 0 | 0 | 0 | h-a worked examples execute in tests but no user-runnable tutorial artifact exists; Phase G D27 precedent. |
| D28 Template/preset | 4 | 4 | 12 | 0 | 4 | h-a real presets/templates count; w-a template name/params are invented profile strings with no reusable content. |
| D29 CLI surface | 5 | 5 | 15 | 0 | 5 | h-a real session command + CLI path from `cmdpack_agent::SPECS` counts; w-a CLI verbs (e.g. `route-skill`) are not shipped `rm-cli` commands — parser over an invented verb is not a CLI surface. |
| D30 Web runtime | 0 | 0 | 20 | 0 | 0 | No browser/web surface executed; `web_plan` is a local tier/fallback model only. Blocked on real web host adoption. |
| D31 Native runtime | 4 | 4 | 0 | 0 | 4 | Real per-workstream type/engine executed in CI test; counted. |
| D32 Distributed worker | 0 | 0 | 20 | 0 | 0 | No distributed worker dispatch executed; chunk/lease/verify is an in-process model only. Blocked on real worker transport. |
| D33 Cache/streaming | 1 | 1 | 17 | 17 | 18 | Real per-workstream type/engine executed in CI test; counted. |
| D34 Low-resource fallback | 4 | 2 | 15 | 15 | 17 | h-a A03/A10 budget/context fallback counts; A01/A20 capability caps are not low-resource fallback. w-a low-resource plan (scale + named loss) counts. |
| D35 Quality tiers | 4 | 0 | 15 | 15 | 15 | h-a autonomy/severity/policy/capability tiers are not quality tiers; w-a preview/review/final/archival settings + promotion gate counts. |
| D36 Opt-in telemetry | 0 | 0 | 20 | 0 | 0 | No telemetry transport/consent surface executed; spool is a local opt-in model only. Blocked on real sender + consent wiring. |
| D37 Cost controls | 4 | 4 | 12 | 12 | 16 | Real per-workstream type/engine executed in CI test; counted. |
| D38 Approval gates | 5 | 5 | 12 | 12 | 17 | Real per-workstream type/engine executed in CI test; counted. |
| D39 Backup/recovery | 18 | 18 | 0 | 0 | 18 | Real per-workstream type/engine executed in CI test; counted. |
| D40 Concurrency | 3 | 3 | 13 | 13 | 16 | Real per-workstream type/engine executed in CI test; counted. |
| D41 Plugin boundary | 3 | 3 | 15 | 0 | 3 | h-a unregistered-tool refusal on the real boundary counts; w-a hook names are invented and no plugin executes. |
| D42 Interop/DCC | 0 | 0 | 18 | 0 | 0 | No glTF/USD/Blender or other DCC exchange executed; envelope/loss model only. Blocked on real DCC adapter (Blender absent on runner). |
| D43 Asset pipeline | 5 | 4 | 13 | 13 | 17 | h-a A09 asserts a constant frame hash only; other h-a asset behaviour and w-a hash-relink/license/derivatives count. |
| D44 Data privacy | 12 | 12 | 5 | 5 | 17 | Real per-workstream type/engine executed in CI test; counted. |
| D45 API compatibility | 4 | 4 | 15 | 0 | 4 | h-a pins real exported contract fields/schema; w-a `api_surface` names are mostly invented, not the shipped registry. |
| D46 Deprecation | 0 | 0 | 19 | 0 | 0 | w-a deprecated subject is invented; no real deprecated API, warning emitted by shipped code, or removal window in force. |
| D47 Release gate | 0 | 0 | 20 | 0 | 0 | No release pipeline/gate executed; evidence checklist model only. Blocked on signing keys / first tagged release proof. |
| D48 Acceptance demo | 16 | 16 | 0 | 0 | 16 | Real per-workstream type/engine executed in CI test; counted. |
| D49 Proof artifact | 17 | 17 | 0 | 0 | 17 | Real per-workstream type/engine executed in CI test; counted. |
| D50 Ownership/runbook | 0 | 0 | 20 | 0 | 0 | Owner is a role string (`agentic-studio/aXX-owner`), not a named person. Blocked-human: named owner + support path per workstream. |
| **Total** | **220** | **198** | **348** | **132** | **330** | 238 candidates count zero (below) |

## Newly countable: 330 cells

Phase H counted 198 of 220; w-a counted 132 of 348.
Exact counted RM cells, by workstream (h-a + w-a combined):

- A01: RM-2008, RM-2012, RM-2013, RM-2018, RM-2019, RM-2023, RM-2024, RM-2029, RM-2033, RM-2035, RM-2037, RM-2038, RM-2039, RM-2040, RM-2043, RM-2044, RM-2049 (17)
- A02: RM-2058, RM-2062, RM-2064, RM-2068, RM-2069, RM-2073, RM-2074, RM-2079, RM-2083, RM-2084, RM-2085, RM-2087, RM-2088, RM-2089, RM-2090, RM-2093, RM-2094, RM-2095, RM-2099 (19)
- A03: RM-2108, RM-2112, RM-2119, RM-2123, RM-2124, RM-2129, RM-2133, RM-2134, RM-2135, RM-2139, RM-2141, RM-2143, RM-2144, RM-2145, RM-2149 (15)
- A04: RM-2158, RM-2162, RM-2169, RM-2173, RM-2183, RM-2184, RM-2185, RM-2187, RM-2188, RM-2189, RM-2190, RM-2191, RM-2193, RM-2194, RM-2198, RM-2199 (16)
- A05: RM-2208, RM-2213, RM-2215, RM-2216, RM-2218, RM-2219, RM-2223, RM-2228, RM-2229, RM-2233, RM-2234, RM-2235, RM-2237, RM-2238, RM-2239, RM-2240, RM-2241, RM-2243, RM-2244, RM-2245, RM-2248, RM-2249 (22)
- A06: RM-2258, RM-2262, RM-2263, RM-2264, RM-2268, RM-2269, RM-2272, RM-2273, RM-2278, RM-2281, RM-2283, RM-2284, RM-2285, RM-2287, RM-2288, RM-2289, RM-2290, RM-2293, RM-2294, RM-2298, RM-2299 (21)
- A07: RM-2308, RM-2312, RM-2313, RM-2315, RM-2318, RM-2323, RM-2324, RM-2333, RM-2334, RM-2335, RM-2337, RM-2338, RM-2339, RM-2340, RM-2343, RM-2344, RM-2348, RM-2349 (18)
- A08: RM-2358, RM-2362, RM-2363, RM-2365, RM-2368, RM-2369, RM-2373, RM-2374, RM-2383, RM-2384, RM-2385, RM-2387, RM-2388, RM-2389, RM-2390, RM-2393, RM-2394, RM-2398, RM-2399 (19)
- A09: RM-2408, RM-2413, RM-2415, RM-2417, RM-2418, RM-2419, RM-2428, RM-2433, RM-2434, RM-2438, RM-2439, RM-2440, RM-2444, RM-2448 (14)
- A10: RM-2458, RM-2462, RM-2468, RM-2473, RM-2474, RM-2484, RM-2485, RM-2487, RM-2488, RM-2489, RM-2493, RM-2494, RM-2498, RM-2499 (14)
- A11: RM-2508, RM-2512, RM-2514, RM-2515, RM-2516, RM-2519, RM-2522, RM-2523, RM-2524, RM-2531, RM-2535, RM-2537, RM-2538, RM-2540, RM-2543, RM-2548, RM-2549 (17)
- A12: RM-2558, RM-2562, RM-2563, RM-2573, RM-2574, RM-2583, RM-2584, RM-2593, RM-2594, RM-2598, RM-2599 (11)
- A13: RM-2608, RM-2612, RM-2618, RM-2619, RM-2623, RM-2629, RM-2633, RM-2634, RM-2637, RM-2638, RM-2639, RM-2640, RM-2643, RM-2645, RM-2649 (15)
- A14: RM-2658, RM-2662, RM-2663, RM-2664, RM-2668, RM-2672, RM-2673, RM-2681, RM-2683, RM-2684, RM-2685, RM-2687, RM-2688, RM-2689, RM-2690, RM-2693, RM-2694, RM-2698 (18)
- A15: RM-2708, RM-2713, RM-2718, RM-2719, RM-2723, RM-2733, RM-2734, RM-2735, RM-2737, RM-2738, RM-2739, RM-2740, RM-2743, RM-2748, RM-2749 (15)
- A16: RM-2758, RM-2762, RM-2763, RM-2765, RM-2768, RM-2769, RM-2773, RM-2783, RM-2784, RM-2785, RM-2787, RM-2788, RM-2789, RM-2790, RM-2793, RM-2794, RM-2798 (17)
- A17: RM-2812, RM-2813, RM-2818, RM-2819, RM-2823, RM-2824, RM-2833, RM-2834, RM-2837, RM-2838, RM-2839, RM-2840, RM-2844, RM-2848, RM-2849 (15)
- A18: RM-2858, RM-2869, RM-2873, RM-2874, RM-2883, RM-2884, RM-2885, RM-2889, RM-2893, RM-2894, RM-2898, RM-2899 (12)
- A19: RM-2908, RM-2912, RM-2913, RM-2914, RM-2918, RM-2922, RM-2923, RM-2924, RM-2928, RM-2931, RM-2933, RM-2934, RM-2935, RM-2937, RM-2938, RM-2939, RM-2940, RM-2943, RM-2944, RM-2948, RM-2949 (21)
- A20: RM-2962, RM-2963, RM-2966, RM-2969, RM-2973, RM-2974, RM-2983, RM-2987, RM-2988, RM-2989, RM-2990, RM-2994, RM-2998, RM-2999 (14)

## Counted zero: 238 cells

Phase H zeroed 22: D17 ×10 (all except A09 RM-2417),
D27 ×5, D35 ×4, D34 ×2 (A01 RM-2034, A20 RM-2984),
D43 ×1 (A09 RM-2443). Exact list:

- A01: RM-2034 (1)
- A03: RM-2117 (1)
- A06: RM-2267, RM-2277 (2)
- A07: RM-2317 (1)
- A08: RM-2367 (1)
- A09: RM-2443 (1)
- A10: RM-2467 (1)
- A11: RM-2527 (1)
- A12: RM-2567, RM-2585 (2)
- A13: RM-2635 (1)
- A14: RM-2677 (1)
- A16: RM-2767 (1)
- A17: RM-2817, RM-2827, RM-2835 (3)
- A18: RM-2867 (1)
- A19: RM-2917, RM-2927 (2)
- A20: RM-2984, RM-2985 (2)

w-a zeroed 216: D30 ×20, D32 ×20, D36 ×20, D47 ×20,
D50 ×20, D42 ×18, D46 ×19, D20 ×17, D29 ×15, D41 ×15,
D45 ×15, D28 ×12, D17 ×5. Exact list:

- A01: RM-2030, RM-2032, RM-2036, RM-2042, RM-2047, RM-2050 (6)
- A02: RM-2070, RM-2078, RM-2080, RM-2082, RM-2086, RM-2091, RM-2092, RM-2096, RM-2097, RM-2100 (10)
- A03: RM-2120, RM-2130, RM-2132, RM-2136, RM-2142, RM-2146, RM-2147, RM-2150 (8)
- A04: RM-2167, RM-2170, RM-2178, RM-2179, RM-2180, RM-2182, RM-2186, RM-2192, RM-2195, RM-2196, RM-2197, RM-2200 (12)
- A05: RM-2220, RM-2230, RM-2232, RM-2236, RM-2242, RM-2246, RM-2247, RM-2250 (8)
- A06: RM-2270, RM-2279, RM-2280, RM-2282, RM-2286, RM-2291, RM-2292, RM-2295, RM-2296, RM-2297, RM-2300 (11)
- A07: RM-2320, RM-2328, RM-2329, RM-2330, RM-2332, RM-2336, RM-2341, RM-2342, RM-2345, RM-2346, RM-2347, RM-2350 (12)
- A08: RM-2370, RM-2378, RM-2379, RM-2380, RM-2382, RM-2386, RM-2391, RM-2395, RM-2396, RM-2397, RM-2400 (11)
- A09: RM-2420, RM-2429, RM-2430, RM-2432, RM-2436, RM-2441, RM-2442, RM-2445, RM-2446, RM-2447, RM-2450 (11)
- A10: RM-2470, RM-2478, RM-2479, RM-2480, RM-2482, RM-2486, RM-2491, RM-2492, RM-2495, RM-2496, RM-2497, RM-2500 (12)
- A11: RM-2517, RM-2528, RM-2529, RM-2530, RM-2532, RM-2536, RM-2541, RM-2542, RM-2545, RM-2546, RM-2547, RM-2550 (12)
- A12: RM-2570, RM-2578, RM-2579, RM-2580, RM-2582, RM-2586, RM-2591, RM-2592, RM-2595, RM-2596, RM-2597, RM-2600 (12)
- A13: RM-2620, RM-2628, RM-2630, RM-2632, RM-2636, RM-2641, RM-2642, RM-2646, RM-2647, RM-2650 (10)
- A14: RM-2667, RM-2670, RM-2678, RM-2679, RM-2680, RM-2682, RM-2686, RM-2691, RM-2692, RM-2695, RM-2696, RM-2697, RM-2700 (13)
- A15: RM-2717, RM-2720, RM-2728, RM-2729, RM-2730, RM-2732, RM-2736, RM-2741, RM-2742, RM-2745, RM-2746, RM-2747, RM-2750 (13)
- A16: RM-2770, RM-2778, RM-2779, RM-2780, RM-2782, RM-2786, RM-2791, RM-2792, RM-2795, RM-2796, RM-2797, RM-2800 (12)
- A17: RM-2820, RM-2828, RM-2829, RM-2830, RM-2832, RM-2836, RM-2841, RM-2845, RM-2846, RM-2847, RM-2850 (11)
- A18: RM-2870, RM-2879, RM-2880, RM-2882, RM-2886, RM-2891, RM-2892, RM-2895, RM-2896, RM-2897, RM-2900 (11)
- A19: RM-2920, RM-2929, RM-2930, RM-2932, RM-2936, RM-2941, RM-2942, RM-2945, RM-2946, RM-2947, RM-2950 (11)
- A20: RM-2967, RM-2979, RM-2980, RM-2982, RM-2986, RM-2992, RM-2995, RM-2996, RM-2997, RM-3000 (10)

## Blocked / partial (not counted, named next step)

- Blocked-human: D50 ×20 — named owner, support path and
  escalation per workstream (role strings do not count);
  runbook drill evidence.
- Blocked-external: D30 ×20 real browser/web host adoption
  of `web_plan` tiers; D32 ×20 real distributed worker
  dispatch/transport; D36 ×20 telemetry sender + consent
  wiring; D42 ×18 real DCC exchange (glTF/USD/Blender;
  Blender absent on CI runner); D47 ×20 signing keys /
  tagged-release gate proof.
- Partial, adopt-then-recount: w-a D29 (ship the verbs in
  `rm-cli` or map to real commands), D45 (pin the real
  registry surface), D46 (deprecate a real API with
  shipped warnings), D28 (real template content), D41
  (execute hooks through the plugin runtime), D17 (mount
  label packs on a real surface + screen-reader verdict),
  D20 (migrate a real old-version fixture); h-a D17
  (mounted a11y surface), D27 (user-runnable tutorial),
  D35 (real quality-tier settings), D34 A01/A20 (real
  low-resource fallback), D43 A09 (real asset behaviour).
- Limits on counted cells, stated plainly: h-a D12 is a
  generous wall-clock budget over scaled real executions,
  not a hardware/GPU benchmark; D08/D39/D49 share
  serde/digest/backup/manifest mechanics but run on each
  workstream's real type with its own validator and pinned
  verdict fields (manifests are generated in-test, not
  archived/signed; float fields in A06/A09/A16 D08
  round-trip within 1e-12, not bit-exact through JSON); D22/D31 are native in-process, not a
  live editor/GPU session; D48 is an executed acceptance
  scenario in-test, not a user-visible demo. w-a counted
  engines are wired and CI-tested but not yet enforced in
  the live session command path; adoption into that path
  is the follow-up, and no counted cell claims it.
