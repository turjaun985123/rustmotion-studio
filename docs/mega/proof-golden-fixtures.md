# Golden fixture specs (D23, all domains)

Judge: `crates/rm-core/src/proof_golden.rs`. Live today:
`tests/golden/stats.json` (spinning-cube frame 15,
character-walk frame 50, fox-dialogue frame 150;
tolerances mean 3.0, stddev 3.0, block-hash hamming 10)
checked by inline Python in CI, plus the migration
golden-frame proof. Phase B replaces the inline script
with `judge_frame` so the rule is unit-tested once.

## Laws

1. **Statistics and hashes, never committed PNGs.**
   Rendered frames are CI artifacts (14-day retention),
   delivered to the user as zips, never pushed to GitHub.
2. **Update only after visual inspection, in the same
   commit that intentionally changes pixels**, with a
   stated reason; hamming jump > 20 needs a second
   reviewer (`judge_golden_update`).
3. **A broken fixture is Invalid, not Fail.** Bad hash,
   NaN statistics, zero dimensions report as fixture
   defects so nobody "fixes" pixels to match garbage.
4. **Tolerances absorb encoder/driver noise only.** If a
   tolerance must grow to pass, that is a visual change
   and goes through rule 2.

## Fixture spec per domain

| Domain | Golden kind | Fixture contents | Producer |
| --- | --- | --- | --- |
| A Agent | Text | Routing/tool-call traces for fixed prompts, normalized JSON | Agent eval harness |
| B Script | Text + hash | fox-story edit list hash; VM-vs-interpreter edit equality; diagnostic spans | `script run --dry-run`, differential corpus |
| C Render | Frame stats | One frame per material/lighting/post showcase scene; parity stills stats | llvmpipe render + `frame-stats` |
| D Rig/anim/sim | Hash + stats | Pose hashes at named frames, sim replay hash, retarget pose hash | Evaluate/bake commands |
| E Editor | Screenshot stats | Editor screenshot frame-stats per default tab; Bangla text present | Headless editor screenshot step |
| F Web | Frame stats | Browser-proof frame stats per tier (WebGL2 proven; WebGPU when available, never claimed from SwiftShader) | Headless Chrome proof |
| G Pipeline | Frame + audio + text | Migration frame stats, loudness/true-peak, subtitle SRT/VTT text, manifest canonical form | Export/finish steps, ffprobe |
| H Trust | Text | SBOM component count floor, compat matrix snapshot, error-code registry snapshot | SBOM/dashboard generation |

## Adding a golden (procedure)

1. Render/produce the artifact in CI; download the
   artifact; **inspect the stills**.
2. Record statistics/hash with the producer command
   (`rustmotion frame-stats <png>` for frames).
3. Add the entry with a stable id
   (`<scene>/frame_<NNNNNN>`), tolerances defaulting to
   `FrameTolerances::default()` unless the fixture note
   justifies otherwise.
4. Same commit as the intentional change; commit message
   states the reason (rule 2 fields).
5. CI golden step must pass on that commit; a golden
   added without a green run is unverified.

## Remaining

Per-workstream fixtures (C04 material matrix, C07 shadow
scenes, D02 skinning poses, E05 curve states, F02/F03
tier frames, G15 finishing outputs) are specs above, not
committed fixtures. Each domain slice instantiates its
rows; `validate_golden_set` guards the set once wired.
