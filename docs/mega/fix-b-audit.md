# Domain B fix-phase audit — RMScript RM-3001..4000

Branch `fix/domain-b` (from `origin/main` b399eec, counted
3,247/10,000), merging `origin/mega/w-b` (0799a93, 330 written
cells) and `origin/mega/h-b` (f3149fa, 282 claimed cells).
Wiring: `proof_b_catalog`, `proof_b_core`, `proof_b_runtime`,
`proof_b_tools`, `write_b_ops`, `write_b_core`,
`write_b_runtime`, `write_b_tools`, `write_b_catalog` declared
in `crates/rm-script/src/lib.rs`, plus `domain_b_registry`
(reachable executed reports + exact partition surface; no
invented CLI/session/MCP/web/distributed/telemetry/DCC/release
surface). Integrator fixes before CI: the B15 fixture tagged
D16 (already prior-counted) while its catalog claimed D18
with no D18 check \u2014 D16 is now recorded prior-strengthened
(10 tags, docs updated) and a genuine D18 budget-stop
recovery rerun check was added, preserving the partition;
and the B03 write fixture's invalid `\uXXXX` escapes were
corrected to Rust `\u{XXXX}` form (same codepoints).
`PROGRAM_STATUS.md` ledger total is NOT edited here; the
coordinator promotes cells from this audit after CI green.

## Partition / overlaps resolved

- Domain B = 20 workstreams × 50 dimensions = 1,000 cells:
  prior-counted 368 + h-b claimed 282 + w-b written 330 +
  D50 open 20 = 1,000 exactly. `domain_b_registry::
  domain_b_partition` enforces disjointness in CI.
- Prior-counted 368 is implied by the two catalogs and
  consistent with `PROGRAM_STATUS.md`: script pack 92
  (Phase B) plus Phase C D05/D06 surface instances, Phase E
  A+B evidence, Phase F A+B remaining dimensions and Phase G
  envelope-zeroing left exactly these cells open; D50 was
  claimed in Phase E but counted zero in every phase
  (role + runbook, no named owner), so it is open, not prior.
- h-b claimed 282 = 426 Phase G envelope cells − 144 not
  replaced. The 144 not-replaced cells are a subset of w-b
  written 330; the other 186 are D32/D36/D47 ×20, D42 ×18
  (B07/B18 prior) and 108 surface/define cells
  (D02/D03/D04/D05/D07/D10/D27/D29/D30 where open).
- h-b and w-b RM sets are disjoint (verified mechanically);
  neither re-claims prior-counted cells. h-b also carries 10
  prior-strengthened tags and w-b 20 D50 strengthening tags;
  neither adds new count.
- Candidate pool for newly-countable cells: 282 + 330 = 612.

## Counting rule (Phase G / Domain A precedent)

Generic seeded envelope / profile-pin-only evidence counts
zero. A cell counts only where a real per-workstream type,
validator, command, or dimension engine operating on a
subject derived from that workstream’s real fixture is
executed by a CI test. External-surface dimensions count
zero unless the real surface executes: no browser (D30), no
worker dispatch (D32), no telemetry transport (D36), no DCC
exchange (D42), no release pipeline (D47), no named owner
(D50). Invented-surface evidence also counts zero. The
decisive w-b finding: its dimension engines are fed template
strings (`bXX open/edit/save`, `bXX-v1..v3`, `bXX-a..d` cache
keys, `bXX snapshot payload`, invented `script_run_bXX` /
`script_bXX` / `bXX-plugin` / `bXX_old` names, identical
no-input `quality_tiers()` / `concurrency_cas()`), with the
fixture script output merely appended to the check text —
the engine subject is not derived from the workstream
artifact, unlike Domain A w-a subjects built from real
`agent_*` types. Those cells are written/partial, not
deleted: the code stays wired and CI-tested as
infrastructure and can be re-audited when fed real subjects
or adopted into a live surface.

## Per-dimension audited table

| Dimension | h-b claimed | h-b counted | w-b written | w-b counted | Newly countable | Reason where downgraded |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| D02 Domain model/schema | 0 | 0 | 5 | 0 | 0 | w-b schema names/fields are invented (`bXX-model`, id/value), not the shipped model — invented-surface, zero. |
| D03 Identity/references | 0 | 0 | 3 | 0 | 0 | w-b ids/refs are invented (`bXX-root`/`bXX-child`), not shipped identity rules — zero. |
| D04 Command/session API | 0 | 0 | 18 | 0 | 0 | w-b session commands `script_run_bXX` are not in the session registry (real command is `script_run`); a local validator over an invented name is not a session surface — zero. |
| D05 RMScript API | 0 | 0 | 6 | 0 | 0 | w-b resolves the identical `range`/`map`/`fold` trio for six unrelated workstreams — profile-pin, not that workstream’s script API — zero. |
| D07 Agent/MCP tool | 0 | 0 | 20 | 0 | 0 | w-b MCP tools `script_bXX` are invented; no such tool is registered or dispatched — zero. |
| D08 Import/export | 14 | 14 | 0 | 0 | 14 | h-b real round-trips/exports of each workstream’s own type (format, edit/pose/manifest/snapshot/trace/scheduler/profile/debug state, bytecode) executed in CI; counted. |
| D10 Error taxonomy | 0 | 0 | 14 | 0 | 0 | w-b code `RMS-BUDGET` is invented (shipped codes are the RMS-Lxx lint catalog and typed `ErrorKind`); taxonomy over an invented code — zero. |
| D11 Determinism | 1 | 1 | 0 | 0 | 1 | h-b seeded case generation reproducible by seed; counted. |
| D12 Performance budget | 15 | 15 | 0 | 0 | 15 | h-b deterministic instruction/op counts from the real fixture run against a budget (not wall-clock/hardware); counted with that limit. |
| D13 Memory budget | 18 | 18 | 0 | 0 | 18 | h-b measured heap estimate against a cap plus bounded structures (queue purge, stepper cap, node reduction, completion limit); counted. |
| D14 Security/capability | 7 | 4 | 1 | 1 | 5 | Counted where a real capability/budget boundary executes (h-b B01/B14/B15/B17, w-b B02 via real `Capabilities`). h-b B09 cycle rejection, B19 assert gate and B20 migration-note gate are validation/governance, not security — zero. |
| D15 Audit/provenance | 6 | 6 | 8 | 0 | 6 | h-b audit/provenance outputs of the real fixture (fired order, opt stats, profile provenance, call stack, references, change record); counted. w-b hash chain over invented `bXX open/edit/save` events — generic envelope, zero. |
| D16 Observability | 3 | 3 | 0 | 0 | 3 | h-b trace/status/opt observability of the real fixture; counted. |
| D17 Accessibility/localization | 17 | 0 | 0 | 0 | 0 | h-b Bangla labels/identifiers/dialogue preservation only; no mounted accessibility surface or contrast gate — Phase F/Domain A D17 precedent, zero. |
| D18 Undo/recovery | 10 | 6 | 9 | 0 | 6 | Counted where recovery actually executes (h-b snapshot restore, lock rollback, replay, debugger resume, grant restore, budget-stop rerun). h-b cancel-timer, rename-digest, failure-report and deprecation-warning relabels zero; w-b journal over invented `bXX-vN` states zero. |
| D19 Collaboration/diff | 11 | 11 | 3 | 0 | 11 | h-b semantic diffs of real fixture state; counted. w-b merge over invented name/left/right maps — generic, zero. |
| D20 Versioning/migration | 14 | 6 | 1 | 0 | 6 | Counted only for real version/migration surfaces (h-b retime migration, manifest semver, cell version, stable capability names, bytecode version, profile fields version). h-b annotation/edit round-trips, kind table, total order, no-backwards-time, breakpoint ids, position encoding and seed naming are not versioning — zero. w-b generic 1.0→1.1 migration with no old fixture — Domain A D20 precedent, zero. |
| D22 Integration tests | 0 | 0 | 2 | 2 | 2 | w-b B08/B09 run the fixture script on both real engines with edit collection; counted. |
| D23 Golden fixtures | 15 | 15 | 0 | 0 | 15 | h-b golden outputs/fixtures of the real fixture; counted. |
| D24 Fuzz/property | 13 | 13 | 0 | 0 | 13 | h-b domain-specific malformed/property sweeps; counted. |
| D27 Tutorial/example | 0 | 0 | 2 | 0 | 0 | w-b tutorial check runs a script in-test but no user-runnable tutorial artifact exists — Domain A D27 precedent, zero. |
| D28 Template/preset | 15 | 10 | 0 | 0 | 10 | Counted for real reusable presets/templates (h-b interface, easing, asset set, extension, default grants, optimization, cost, breakpoint, snippet, edition). h-b grammar-production inventory, fixture-local reactive graph, subscription pattern, task-plan numbers and profiler attribution relabels zero. |
| D29 CLI surface | 0 | 0 | 20 | 0 | 0 | w-b `cli_parse` is an invented local parser (accepts `format`, shipped verb is `rustmotion script fmt`); the real CLI never executes — invented-surface, zero. |
| D30 Web runtime | 0 | 0 | 20 | 0 | 0 | No browser/web surface executed; `web_tier` is a local tier model — blocked-external, zero. |
| D31 Native runtime | 0 | 0 | 2 | 2 | 2 | w-b B08/B09 headless native run under tightened limits on the real engine; counted. |
| D32 Distributed worker | 0 | 0 | 20 | 0 | 0 | No distributed worker dispatch/transport executed; in-process lease model only — blocked-external, zero. |
| D33 Cache/streaming | 8 | 4 | 10 | 0 | 4 | Counted for real invalidation/cache/streaming behaviour (h-b seeded stream, dependents invalidation, task streaming, dispatch cache). h-b event-window, version-selection, profile-merge and case-filter relabels zero; w-b LRU over invented `bXX-a..d` keys generic, zero. |
| D34 Low-resource fallback | 11 | 5 | 6 | 0 | 5 | Counted only for real fallback under constraint (h-b tight-limits scene build, fewer-node form, completion limit, subset run, old-script fallback). h-b caps/bounded-sample/bounded-pose/bounded-drain/step-over/hot-lines-limit are bounds, not low-resource fallback — Domain A D34 precedent, zero. w-b identical `low_resource(512,false)` plan for every workstream — profile-pin, zero. |
| D35 Quality tiers | 7 | 0 | 13 | 0 | 0 | h-b budget/opt/cost/report/semantic/case/edition tiers are not preview/review/final/archival quality tiers — Domain A D35 precedent, zero. w-b `quality_tiers()` takes no workstream input and is identical everywhere — profile-pin, zero. |
| D36 Opt-in telemetry | 0 | 0 | 20 | 0 | 0 | No telemetry transport/consent surface executed; local consent/queue model only — blocked-external, zero. |
| D37 Cost controls | 18 | 18 | 0 | 0 | 18 | h-b instruction/cost/task/case budgets from the real run; counted (op-count limit as D12). |
| D38 Approval gates | 8 | 8 | 10 | 0 | 8 | h-b approval/validation gates on the real fixture path; counted. w-b gate over invented `export bXX` action generic, zero. |
| D39 Backup/recovery | 6 | 4 | 13 | 0 | 4 | Counted for real serialize/restore of the workstream state (h-b scheduler, profile ×2, report). h-b rename-digest and migration-note relabels zero; w-b snapshot of invented `bXX snapshot payload` generic, zero. |
| D40 Concurrency | 10 | 5 | 8 | 0 | 5 | Counted for real stale-state rejection (h-b stale edits/pose/read/rename, checksum-change alarm). h-b duplicate-command, grant-intersection, cold-site and ignore-count relabels zero; w-b identical no-input CAS model generic, zero. |
| D41 Plugin boundary | 8 | 0 | 9 | 0 | 0 | h-b replaced cells are builtin/handler/watch/LSP/runner/edition boundary relabels, not a capability-scoped plugin hook (the real B08 plugin boundary was already prior-counted) — zero. w-b plugin/hook names invented (`bXX-plugin`, `on_bXX`), no plugin executes — zero. |
| D42 Interop/DCC | 0 | 0 | 18 | 0 | 0 | No DCC exchange executed; glTF-JSON/USDA text round-trip of invented nodes is a local model — blocked-external, zero. |
| D43 Asset pipeline | 0 | 0 | 17 | 0 | 0 | w-b asset identity/hash over invented `bXX-asset`/`assets/bXX.png` — generic envelope, zero (real B07 asset identity was already prior-counted). |
| D44 Data privacy | 7 | 3 | 12 | 0 | 3 | Counted for real privacy behaviour (h-b watch read-only, profile counts-only, occurrence skipping). h-b path-traversal/export-capability/forbidden-capability checks are security, not privacy — zero. w-b redaction of invented token record generic, zero. |
| D45 API compatibility | 13 | 13 | 4 | 0 | 13 | h-b pins real exported contract (catalog signatures, bytecode/language version, diagnostic codes, debug/profile fields, stdlib signatures); counted. w-b generic 1.0→1.1 compat policy over invented versions — zero. |
| D46 Deprecation | 3 | 2 | 15 | 0 | 2 | Counted for real deprecation surface (h-b diagnostic codes never reused, RMS-L06 deprecated-name lint with quick fix). h-b B12 forbidden-capability relabel zero; w-b deprecated subject `bXX_old` invented — Domain A D46 precedent, zero. |
| D47 Release gate | 0 | 0 | 20 | 0 | 0 | No release pipeline/gate executed; evidence-checklist model only — blocked-external, zero. |
| D48 Acceptance demo | 8 | 8 | 1 | 1 | 9 | Executed acceptance scenario in-test on the real fixture (h-b ×8, w-b B08); counted, not a user-visible demo. |
| D49 Proof artifact | 16 | 16 | 0 | 0 | 16 | h-b rendered proof report with digest over the real fixture checks; counted (generated in-test, not archived/signed). |
| **Total** | **282** | **208** | **330** | **6** | **214** | 398 candidates count zero (below) |

## Newly countable: 214 cells

Phase H counted 208 of 282; w-b counted 6 of 330
(w-b D14 B02, D22 B08/B09, D31 B08/B09, D48 B08 — the only
w-b cells where a real surface executes on the workstream
fixture). Exact counted RM cells, by workstream
(h-b + w-b combined):

- B01: RM-3008, RM-3012, RM-3013, RM-3014, RM-3023, RM-3024, RM-3037, RM-3045, RM-3049 (9)
- B02: RM-3062, RM-3063, RM-3064, RM-3073, RM-3074, RM-3078, RM-3087, RM-3095, RM-3096, RM-3098, RM-3099 (11)
- B03: RM-3112, RM-3113, RM-3123, RM-3124, RM-3128, RM-3133, RM-3137, RM-3145, RM-3149 (9)
- B04: RM-3162, RM-3163, RM-3184, RM-3187, RM-3188, RM-3190, RM-3195 (7)
- B05: RM-3208, RM-3212, RM-3213, RM-3220, RM-3224, RM-3237, RM-3245, RM-3249 (8)
- B06: RM-3258, RM-3262, RM-3263, RM-3273, RM-3274, RM-3287, RM-3290, RM-3295, RM-3299 (9)
- B07: RM-3312, RM-3313, RM-3319, RM-3323, RM-3324, RM-3328, RM-3337, RM-3345, RM-3348, RM-3349 (10)
- B08: RM-3358, RM-3362, RM-3363, RM-3369, RM-3370, RM-3372, RM-3373, RM-3374, RM-3378, RM-3381, RM-3387, RM-3398, RM-3399 (13)
- B09: RM-3408, RM-3412, RM-3413, RM-3418, RM-3420, RM-3422, RM-3423, RM-3431, RM-3433, RM-3437, RM-3440, RM-3448, RM-3449 (13)
- B10: RM-3458, RM-3462, RM-3463, RM-3466, RM-3468, RM-3469, RM-3474, RM-3487, RM-3498, RM-3499 (10)
- B11: RM-3508, RM-3513, RM-3515, RM-3516, RM-3519, RM-3523, RM-3524, RM-3533, RM-3537, RM-3539, RM-3548, RM-3549 (12)
- B12: RM-3558, RM-3568, RM-3569, RM-3570, RM-3573, RM-3578, RM-3595, RM-3599 (8)
- B13: RM-3612, RM-3613, RM-3618, RM-3623, RM-3624, RM-3637, RM-3638, RM-3640 (8)
- B14: RM-3658, RM-3663, RM-3664, RM-3665, RM-3666, RM-3669, RM-3673, RM-3678, RM-3684, RM-3688, RM-3695, RM-3698, RM-3699 (13)
- B15: RM-3708, RM-3714, RM-3715, RM-3718, RM-3719, RM-3720, RM-3728, RM-3733, RM-3737, RM-3738, RM-3739, RM-3745, RM-3748, RM-3749 (14)
- B16: RM-3758, RM-3762, RM-3763, RM-3765, RM-3768, RM-3769, RM-3773, RM-3774, RM-3778, RM-3787, RM-3788, RM-3794, RM-3795, RM-3799 (14)
- B17: RM-3808, RM-3813, RM-3814, RM-3819, RM-3820, RM-3823, RM-3824, RM-3837, RM-3839, RM-3844, RM-3845 (11)
- B18: RM-3862, RM-3863, RM-3865, RM-3873, RM-3878, RM-3884, RM-3887, RM-3888, RM-3890, RM-3894, RM-3896, RM-3899 (12)
- B19: RM-3908, RM-3911, RM-3912, RM-3913, RM-3919, RM-3934, RM-3937, RM-3938, RM-3939, RM-3945 (10)
- B20: RM-3958, RM-3962, RM-3963, RM-3965, RM-3969, RM-3973, RM-3974, RM-3978, RM-3984, RM-3987, RM-3988, RM-3998, RM-3999 (13)

## Counted zero: 398 cells

Phase H zeroed 74: D17 ×17, D35 ×7, D41 ×8, D20 ×8,
D34 ×6, D28 ×5, D40 ×5, D18 ×4, D33 ×4, D44 ×4, D14 ×3,
D39 ×2, D46 ×1 (reasons in the table). Exact list:

- B01: RM-3028 (1)
- B02: RM-3067, RM-3070 (2)
- B03: RM-3134 (1)
- B04: RM-3167, RM-3170, RM-3194 (3)
- B05: RM-3217, RM-3233, RM-3234 (3)
- B06: RM-3267, RM-3284 (2)
- B07: RM-3317, RM-3320, RM-3344 (3)
- B08: RM-3367, RM-3390, RM-3394 (3)
- B09: RM-3414, RM-3417, RM-3428 (3)
- B10: RM-3467, RM-3470, RM-3478, RM-3484, RM-3491 (5)
- B11: RM-3517, RM-3518, RM-3520, RM-3528 (4)
- B12: RM-3567, RM-3585, RM-3590, RM-3596 (4)
- B13: RM-3617, RM-3633, RM-3644 (3)
- B14: RM-3667, RM-3685, RM-3691 (3)
- B15: RM-3717, RM-3735, RM-3740, RM-3741 (4)
- B16: RM-3767, RM-3770, RM-3784, RM-3790, RM-3791 (5)
- B17: RM-3817, RM-3828, RM-3833, RM-3834, RM-3835, RM-3841 (6)
- B18: RM-3868, RM-3870, RM-3885, RM-3889, RM-3891 (5)
- B19: RM-3914, RM-3917, RM-3918, RM-3920, RM-3933, RM-3935, RM-3941 (7)
- B20: RM-3964, RM-3967, RM-3968, RM-3985, RM-3989, RM-3990, RM-3991 (7)

w-b zeroed 324: external-surface D30/D32/D36/D47 ×20 each
+ D42 ×18; invented-surface D04 ×18, D07 ×20, D29 ×20,
D02 ×5, D03 ×3, D10 ×14, D41 ×9, D45 ×4, D46 ×15;
profile-pin D05 ×6; generic-envelope engines D15 ×8,
D18 ×9, D19 ×3, D33 ×10, D34 ×6, D35 ×13, D38 ×10,
D39 ×13, D40 ×8, D43 ×17, D44 ×12; D20 ×1, D27 ×2.
D50 strengthening ×20 also counts zero (not in the 330).
Exact list:

- B01: RM-3004, RM-3007, RM-3015, RM-3018, RM-3019, RM-3029, RM-3030, RM-3032, RM-3033, RM-3034, RM-3035, RM-3036, RM-3038, RM-3039, RM-3040, RM-3041, RM-3042, RM-3043, RM-3044, RM-3046, RM-3047 (21)
- B02: RM-3054, RM-3057, RM-3065, RM-3068, RM-3069, RM-3079, RM-3080, RM-3082, RM-3083, RM-3084, RM-3085, RM-3086, RM-3088, RM-3089, RM-3090, RM-3091, RM-3092, RM-3093, RM-3094, RM-3097 (20)
- B03: RM-3104, RM-3107, RM-3110, RM-3115, RM-3118, RM-3119, RM-3129, RM-3130, RM-3132, RM-3135, RM-3136, RM-3138, RM-3139, RM-3140, RM-3141, RM-3142, RM-3143, RM-3144, RM-3146, RM-3147 (20)
- B04: RM-3157, RM-3179, RM-3180, RM-3182, RM-3183, RM-3185, RM-3186, RM-3189, RM-3191, RM-3192, RM-3196, RM-3197 (12)
- B05: RM-3204, RM-3207, RM-3210, RM-3215, RM-3218, RM-3229, RM-3230, RM-3232, RM-3235, RM-3236, RM-3238, RM-3239, RM-3240, RM-3241, RM-3242, RM-3243, RM-3244, RM-3246, RM-3247 (19)
- B06: RM-3254, RM-3257, RM-3260, RM-3265, RM-3268, RM-3270, RM-3279, RM-3280, RM-3282, RM-3283, RM-3285, RM-3286, RM-3288, RM-3289, RM-3291, RM-3292, RM-3293, RM-3294, RM-3296, RM-3297 (20)
- B07: RM-3304, RM-3307, RM-3315, RM-3318, RM-3329, RM-3330, RM-3332, RM-3333, RM-3334, RM-3335, RM-3336, RM-3338, RM-3339, RM-3340, RM-3341, RM-3346, RM-3347 (17)
- B08: RM-3354, RM-3357, RM-3360, RM-3365, RM-3368, RM-3377, RM-3379, RM-3380, RM-3382, RM-3383, RM-3384, RM-3385, RM-3386, RM-3389, RM-3392, RM-3393, RM-3395, RM-3396, RM-3397 (19)
- B09: RM-3404, RM-3405, RM-3407, RM-3410, RM-3415, RM-3427, RM-3429, RM-3430, RM-3432, RM-3434, RM-3435, RM-3436, RM-3438, RM-3439, RM-3441, RM-3442, RM-3443, RM-3444, RM-3445, RM-3446, RM-3447 (21)
- B10: RM-3454, RM-3455, RM-3457, RM-3460, RM-3479, RM-3480, RM-3482, RM-3485, RM-3486, RM-3488, RM-3489, RM-3492, RM-3493, RM-3494, RM-3495, RM-3496, RM-3497 (17)
- B11: RM-3504, RM-3505, RM-3507, RM-3510, RM-3529, RM-3530, RM-3532, RM-3535, RM-3536, RM-3538, RM-3541, RM-3542, RM-3543, RM-3544, RM-3545, RM-3546, RM-3547 (17)
- B12: RM-3554, RM-3557, RM-3579, RM-3580, RM-3582, RM-3583, RM-3586, RM-3589, RM-3592, RM-3593, RM-3597 (11)
- B13: RM-3604, RM-3607, RM-3610, RM-3629, RM-3630, RM-3632, RM-3634, RM-3635, RM-3636, RM-3642, RM-3647 (11)
- B14: RM-3652, RM-3653, RM-3654, RM-3657, RM-3660, RM-3668, RM-3679, RM-3680, RM-3682, RM-3686, RM-3689, RM-3690, RM-3692, RM-3693, RM-3694, RM-3696, RM-3697 (17)
- B15: RM-3702, RM-3703, RM-3704, RM-3705, RM-3707, RM-3710, RM-3729, RM-3730, RM-3732, RM-3736, RM-3742, RM-3743, RM-3744, RM-3746, RM-3747 (15)
- B16: RM-3755, RM-3757, RM-3760, RM-3779, RM-3780, RM-3782, RM-3783, RM-3785, RM-3786, RM-3789, RM-3792, RM-3793, RM-3796, RM-3797 (14)
- B17: RM-3802, RM-3803, RM-3804, RM-3805, RM-3807, RM-3810, RM-3818, RM-3829, RM-3830, RM-3832, RM-3836, RM-3838, RM-3840, RM-3842, RM-3843, RM-3846, RM-3847 (17)
- B18: RM-3852, RM-3854, RM-3857, RM-3879, RM-3880, RM-3882, RM-3883, RM-3886, RM-3893, RM-3897 (10)
- B19: RM-3902, RM-3904, RM-3907, RM-3910, RM-3929, RM-3930, RM-3932, RM-3936, RM-3940, RM-3942, RM-3943, RM-3944, RM-3946, RM-3947 (14)
- B20: RM-3954, RM-3957, RM-3960, RM-3979, RM-3980, RM-3982, RM-3983, RM-3986, RM-3992, RM-3993, RM-3994, RM-3997 (12)

## Blocked / partial (not counted, named next step)

- Blocked-human: D50 ×20 — named owner, support path and
  escalation per workstream (role strings do not count);
  runbook drill evidence.
- Blocked-external: D30 ×20 real browser/web host adoption;
  D32 ×20 real distributed worker dispatch/transport;
  D36 ×20 telemetry sender + consent wiring; D42 ×18 real
  DCC exchange (glTF/USD/Blender; Blender absent on CI
  runner); D47 ×20 signing keys / tagged-release gate proof.
- Partial, adopt-then-recount: w-b generic engines fed real
  per-workstream subjects (script edits/output, pack state)
  instead of `bXX` template strings (D15/D18/D19/D33/D34/
  D35/D38/D39/D40/D43/D44); w-b D04/D07/D29 mapped to the
  real `script_run` session command, registered MCP tools
  and shipped `rustmotion script` CLI; D02/D03/D10 pinned to
  shipped schemas, id rules and error codes; D05 naming each
  workstream’s real builtins; D41 executing hooks through
  the plugin runtime; D45 pinning the real catalog surface;
  D46 deprecating a real API with shipped warnings; D20
  migrating a real old-version fixture; D27 user-runnable
  tutorial artifact; h-b D17 mounted a11y/localization
  surface + screen-reader verdict; h-b D35 real
  preview/review/final/archival quality-tier settings; h-b
  D41 capability-scoped plugin hook per workstream; h-b
  D20/D28/D33/D34/D39/D40/D44/D14/D18/D46 relabelled checks
  replaced with dimension-true behaviour.
- Limits on counted cells, stated plainly: h-b D12/D37 are
  deterministic instruction/op counts and D13 a heap
  estimate, not wall-clock or hardware/GPU measurement;
  D08/D39/D49 share serde/digest mechanics but run on each
  workstream’s real type (manifests/reports generated
  in-test, not archived/signed); D22/D31 are native
  in-process, not a live editor/GPU session; D48 is an
  executed acceptance scenario in-test, not a user-visible
  demo. Counted w-b cells execute the real engines/catalog
  in-test; no counted cell claims live session/CLI/MCP
  enforcement beyond what the check itself executes.

