# Phase H writer 2 — Domain B envelope replacement, claimed cells

Branch `mega/h-b` off main `84f89c2` (2,917/10,000). Scope:
B01–B20 (RM-3001–4000), the 426 cells claimed by the Phase G
seeded envelope in `docs/mega/g-ab-cells.md` and counted
**zero** in Phase G (generic model, host never executed).
Evidence: `docs/mega/h-b-evidence.md`; fixtures:
`crates/rm-script/src/proof_b_core.rs` (B01–B07),
`proof_b_runtime.rs` (B08–B13), `proof_b_tools.rs`
(B14–B20), partition + validator `proof_b_catalog.rs`.
New files only; nothing wired into `lib.rs` by this writer —
the integrator declares the four `proof_b_*` modules, runs
CI, and only then may the ledger promote cells. No local
builds/tests were run (workspace law: CI is the judge).

## Counting honesty

- **Envelope-replaced: 282 cells.** Each is backed by a
  dimension-tagged check (`Dxx ...`) inside that
  workstream's executed fixture: a workstream-specific
  RMScript program run on both the bytecode VM and the
  reference interpreter (outputs/edits must agree), the
  actual `pack_*` API on positive/negative/boundary
  inputs, and a domain-specific malformed/property sweep.
  `proof_b_catalog::validate` requires each report's tags
  to equal replaced + prior-strengthened exactly.
- **Prior-strengthened: 10 tags** (B05 D23/D28, B06 D28,
  B07 D43, B08 D38/D41, B09 D19, B10 D23, B15 D16/D23) on cells
  already counted in Phase B+F — never re-claimed.
- **Not replaced: 144 cells**, listed per workstream below.
  They stay open: this slice does not prove a live editor
  or GPU host, distributed dispatch (D32), telemetry
  transport (D36), DCC exchange (D42), tagged-release
  proof (D47), named ownership (D50), or the remaining
  dimension behaviours the fixture does not execute
  (e.g. cache/streaming, backup, privacy, asset pipeline
  where no such artifact exists in the fixture).
- D12/D37 rest on deterministic instruction counts from
  the real fixture run, not wall-clock or hardware timing;
  D13 on the run's heap estimate against a cap. The
  integrator may downgrade any cell whose check it judges
  too thin — the cell -> check mapping is explicit.

## Claimed here (envelope-replaced, pending wiring + CI): 282 cells

| WS | Range | Envelope dims | Replaced dims | Replaced RM cells | Count | Not replaced |
| --- | --- | --- | --- | --- | ---: | --- |
| B01 Language grammar | RM-3001–3050 | D08 D12 D13 D14 D15 D18 D19 D23 D24 D28 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 D49 | D08 D12 D13 D14 D23 D24 D28 D37 D45 D49 | RM-3008, RM-3012, RM-3013, RM-3014, RM-3023, RM-3024, RM-3028, RM-3037, RM-3045, RM-3049 | 10 | D15 D18 D19 D33 D34 D35 D38 D39 D40 D41 D43 D44 D46 |
| B02 Type system | RM-3051–3100 | D12 D13 D14 D15 D17 D18 D19 D20 D23 D24 D28 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 D48 D49 | D12 D13 D17 D20 D23 D24 D28 D37 D45 D46 D48 D49 | RM-3062, RM-3063, RM-3067, RM-3070, RM-3073, RM-3074, RM-3078, RM-3087, RM-3095, RM-3096, RM-3098, RM-3099 | 12 | D14 D15 D18 D19 D33 D34 D35 D38 D39 D40 D41 D43 D44 |
| B03 Standard library | RM-3101–3150 | D12 D13 D15 D18 D19 D23 D24 D28 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 D49 | D12 D13 D23 D24 D28 D33 D34 D37 D45 D49 | RM-3112, RM-3113, RM-3123, RM-3124, RM-3128, RM-3133, RM-3134, RM-3137, RM-3145, RM-3149 | 10 | D15 D18 D19 D35 D38 D39 D40 D41 D43 D44 D46 |
| B04 Scene API | RM-3151–3200 | D12 D13 D17 D20 D33 D34 D35 D37 D38 D39 D40 D41 D44 D45 D46 | D12 D13 D17 D20 D34 D37 D38 D40 D44 D45 | RM-3162, RM-3163, RM-3167, RM-3170, RM-3184, RM-3187, RM-3188, RM-3190, RM-3194, RM-3195 | 10 | D33 D35 D39 D41 D46 |
| B05 Animation API | RM-3201–3250 | D08 D12 D13 D15 D17 D18 D20 D24 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 D49 | D08 D12 D13 D17 D20 D24 D33 D34 D37 D45 D49 | RM-3208, RM-3212, RM-3213, RM-3217, RM-3220, RM-3224, RM-3233, RM-3234, RM-3237, RM-3245, RM-3249 | 11 | D15 D18 D35 D38 D39 D40 D41 D43 D44 D46 |
| B06 Rigging API | RM-3251–3300 | D08 D12 D13 D15 D17 D18 D20 D23 D24 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 D49 | D08 D12 D13 D17 D23 D24 D34 D37 D40 D45 D49 | RM-3258, RM-3262, RM-3263, RM-3267, RM-3273, RM-3274, RM-3284, RM-3287, RM-3290, RM-3295, RM-3299 | 11 | D15 D18 D20 D33 D35 D38 D39 D41 D43 D44 D46 |
| B07 Asset API | RM-3301–3350 | D12 D13 D15 D17 D18 D19 D20 D23 D24 D28 D33 D34 D35 D37 D38 D39 D40 D41 D44 D45 D46 D48 D49 | D12 D13 D17 D19 D20 D23 D24 D28 D37 D44 D45 D48 D49 | RM-3312, RM-3313, RM-3317, RM-3319, RM-3320, RM-3323, RM-3324, RM-3328, RM-3337, RM-3344, RM-3345, RM-3348, RM-3349 | 13 | D15 D18 D33 D34 D35 D38 D39 D40 D41 D46 |
| B08 UI and editor API | RM-3351–3400 | D08 D12 D13 D15 D17 D18 D19 D20 D22 D23 D24 D28 D31 D33 D34 D35 D37 D39 D40 D43 D44 D45 D46 D48 D49 | D08 D12 D13 D17 D19 D20 D23 D24 D28 D37 D40 D44 D49 | RM-3358, RM-3362, RM-3363, RM-3367, RM-3369, RM-3370, RM-3373, RM-3374, RM-3378, RM-3387, RM-3390, RM-3394, RM-3399 | 13 | D15 D18 D22 D31 D33 D34 D35 D39 D43 D45 D46 D48 |
| B09 Reactive state | RM-3401–3450 | D08 D12 D13 D14 D15 D17 D18 D20 D22 D23 D28 D31 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 D48 D49 | D08 D12 D13 D14 D17 D18 D20 D23 D28 D33 D37 D40 D48 D49 | RM-3408, RM-3412, RM-3413, RM-3414, RM-3417, RM-3418, RM-3420, RM-3423, RM-3428, RM-3433, RM-3437, RM-3440, RM-3448, RM-3449 | 14 | D15 D22 D31 D34 D35 D38 D39 D41 D43 D44 D45 D46 |
| B10 Event system | RM-3451–3500 | D08 D12 D13 D16 D17 D18 D19 D20 D24 D28 D34 D35 D37 D38 D39 D41 D43 D44 D45 D46 D48 D49 | D08 D12 D13 D16 D17 D18 D19 D20 D24 D28 D34 D37 D41 D48 D49 | RM-3458, RM-3462, RM-3463, RM-3466, RM-3467, RM-3468, RM-3469, RM-3470, RM-3474, RM-3478, RM-3484, RM-3487, RM-3491, RM-3498, RM-3499 | 15 | D35 D38 D39 D43 D44 D45 D46 |
| B11 Deterministic scheduler | RM-3501–3550 | D08 D13 D15 D16 D17 D18 D19 D20 D23 D24 D28 D33 D35 D37 D38 D39 D41 D43 D44 D45 D46 D48 D49 | D08 D13 D15 D16 D17 D18 D19 D20 D23 D24 D28 D33 D37 D39 D48 D49 | RM-3508, RM-3513, RM-3515, RM-3516, RM-3517, RM-3518, RM-3519, RM-3520, RM-3523, RM-3524, RM-3528, RM-3533, RM-3537, RM-3539, RM-3548, RM-3549 | 16 | D35 D38 D41 D43 D44 D45 D46 |
| B12 Sandbox and capabilities | RM-3551–3600 | D08 D17 D18 D19 D20 D23 D28 D33 D35 D39 D40 D43 D45 D46 D49 | D08 D17 D18 D19 D20 D23 D28 D35 D40 D45 D46 D49 | RM-3558, RM-3567, RM-3568, RM-3569, RM-3570, RM-3573, RM-3578, RM-3585, RM-3590, RM-3595, RM-3596, RM-3599 | 12 | D33 D39 D43 |
| B13 Package manager | RM-3601–3650 | D12 D13 D17 D18 D23 D24 D33 D34 D35 D37 D38 D40 D44 | D12 D13 D17 D18 D23 D24 D33 D37 D38 D40 D44 | RM-3612, RM-3613, RM-3617, RM-3618, RM-3623, RM-3624, RM-3633, RM-3637, RM-3638, RM-3640, RM-3644 | 11 | D34 D35 |
| B14 Compiler optimization | RM-3651–3700 | D08 D13 D14 D15 D16 D17 D18 D19 D23 D28 D34 D35 D38 D39 D40 D41 D43 D44 D45 D46 D48 D49 | D08 D13 D14 D15 D16 D17 D19 D23 D28 D34 D35 D38 D41 D45 D48 D49 | RM-3658, RM-3663, RM-3664, RM-3665, RM-3666, RM-3667, RM-3669, RM-3673, RM-3678, RM-3684, RM-3685, RM-3688, RM-3691, RM-3695, RM-3698, RM-3699 | 16 | D18 D39 D40 D43 D44 D46 |
| B15 VM performance | RM-3701–3750 | D08 D14 D15 D17 D18 D19 D20 D28 D33 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 D48 D49 | D08 D14 D15 D17 D18 D19 D20 D28 D33 D35 D37 D38 D39 D40 D41 D45 D48 D49 | RM-3708, RM-3714, RM-3715, RM-3717, RM-3718, RM-3719, RM-3720, RM-3728, RM-3733, RM-3735, RM-3737, RM-3738, RM-3739, RM-3740, RM-3741, RM-3745, RM-3748, RM-3749 | 18 | D43 D44 D46 |
| B16 Debugger | RM-3751–3800 | D08 D12 D13 D15 D17 D18 D19 D20 D23 D24 D28 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 D49 | D08 D12 D13 D15 D17 D18 D19 D20 D23 D24 D28 D34 D37 D38 D40 D41 D44 D45 D49 | RM-3758, RM-3762, RM-3763, RM-3765, RM-3767, RM-3768, RM-3769, RM-3770, RM-3773, RM-3774, RM-3778, RM-3784, RM-3787, RM-3788, RM-3790, RM-3791, RM-3794, RM-3795, RM-3799 | 19 | D33 D35 D39 D43 D46 |
| B17 Profiler | RM-3801–3850 | D08 D13 D14 D17 D18 D19 D20 D23 D24 D28 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 | D08 D13 D14 D17 D19 D20 D23 D24 D28 D33 D34 D35 D37 D39 D41 D44 D45 | RM-3808, RM-3813, RM-3814, RM-3817, RM-3819, RM-3820, RM-3823, RM-3824, RM-3828, RM-3833, RM-3834, RM-3835, RM-3837, RM-3839, RM-3841, RM-3844, RM-3845 | 17 | D18 D38 D40 D43 D46 |
| B18 Language server | RM-3851–3900 | D12 D13 D15 D18 D20 D23 D28 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D46 D49 | D12 D13 D15 D18 D20 D23 D28 D34 D35 D37 D38 D39 D40 D41 D44 D46 D49 | RM-3862, RM-3863, RM-3865, RM-3868, RM-3870, RM-3873, RM-3878, RM-3884, RM-3885, RM-3887, RM-3888, RM-3889, RM-3890, RM-3891, RM-3894, RM-3896, RM-3899 | 17 | D33 D43 |
| B19 Testing framework | RM-3901–3950 | D08 D11 D12 D13 D14 D17 D18 D19 D20 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D45 D46 | D08 D11 D12 D13 D14 D17 D18 D19 D20 D33 D34 D35 D37 D38 D39 D41 D45 | RM-3908, RM-3911, RM-3912, RM-3913, RM-3914, RM-3917, RM-3918, RM-3919, RM-3920, RM-3933, RM-3934, RM-3935, RM-3937, RM-3938, RM-3939, RM-3941, RM-3945 | 17 | D40 D43 D44 D46 |
| B20 Language evolution and compatibility | RM-3951–4000 | D08 D12 D13 D14 D15 D17 D18 D19 D23 D24 D28 D33 D34 D35 D37 D38 D39 D40 D41 D43 D44 D48 D49 | D08 D12 D13 D14 D15 D17 D18 D19 D23 D24 D28 D34 D35 D37 D38 D39 D40 D41 D48 D49 | RM-3958, RM-3962, RM-3963, RM-3964, RM-3965, RM-3967, RM-3968, RM-3969, RM-3973, RM-3974, RM-3978, RM-3984, RM-3985, RM-3987, RM-3988, RM-3989, RM-3990, RM-3991, RM-3998, RM-3999 | 20 | D33 D43 D44 |

Total: envelope 426 = replaced 282 + not replaced 144.

## Integrator wiring

1. `crates/rm-script/src/lib.rs`: `pub mod proof_b_catalog;
   pub mod proof_b_core; pub mod proof_b_runtime;
   pub mod proof_b_tools;`
2. CI fix rounds (fmt/clippy/tests); `proof_b_catalog::validate`
   must pass against the live tree and these docs.
3. Ledger promotion only for the 282 replaced cells above,
   only on CI green; the 144 not-replaced cells and the
   10 prior-strengthened tags add nothing new.
