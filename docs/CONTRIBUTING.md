# Contributing

Thanks for helping build RustMotion Studio. This page covers the
workflow, the verification rules, and the asset/licensing policy.
Design decisions and their reasons live in
[ARCHITECTURE.md](ARCHITECTURE.md); current state in
[../DEVELOPMENT_STATUS.md](../DEVELOPMENT_STATUS.md); the phase
plan in [../ROADMAP.md](../ROADMAP.md).

## Setup

```sh
git clone https://github.com/turjaun985123/rustmotion-studio.git
cd rustmotion-studio
sudo apt install mesa-vulkan-drivers libvulkan1 ffmpeg   # software Vulkan + export
cargo run --release -p rm-cli -- validate projects/examples/spinning-cube
```

The Rust toolchain is pinned by `rust-toolchain.toml` (1.100.1
with rustfmt + clippy); rustup selects it automatically. The
editor additionally needs Node 24 and the WebKitGTK dev libraries
in [EDITOR.md](EDITOR.md).

## Verification: CI is the judge

This project's maintainer rule: **GitHub Actions CI is the
verification of record.** Work on a branch, push it, and let CI
build, lint, test, and headless-render the examples on lavapipe.
Report the CI verdict for the exact commit — green or red — and
read the failing log before changing code. Do not claim "tests
pass" from anything other than a green CI run on that commit;
until then the work is unverified.

What CI runs (`.github/workflows/ci.yml`, core + editor jobs):

- `cargo fmt --check` and clippy with warnings denied
  (`-D warnings`), core workspace and Tauri shell alike;
- unit tests for all crates, editor bridge tests including a real
  preview render on lavapipe, frontend typecheck + vitest;
- release CLI build; validate/render/verify of the example
  projects; MP4 export with ffprobe assertions; subtitle still
  extraction; distributed-render simulation including proving
  assembly refuses a missing chunk; golden-image statistics
  comparison (below);
- editor frontend build, Tauri shell build, headless-Chrome
  screenshot of the demo UI.

So before pushing, make sure your change is formatted
(`cargo fmt`), clippy-clean in intent, and covered by tests where
behavior changes. Never turn CI green by skipping jobs, adding
`continue-on-error`, or weakening a check. Batch related fixes
into one push instead of spamming pushes to guess your way to
green.

Determinism is a hard requirement: evaluation must stay a pure
function of frame number (no wall clock, no unseeded randomness,
no render-order dependence). Unsupported features must be typed
errors, never silent wrong output. New crates are created only
when a phase needs them.

## Golden-image tests

No golden PNGs are committed. Instead, CI renders known frames
and compares `rustmotion frame-stats <png>` output — dimensions,
per-channel mean/stddev, 8×8 block-average hash — against
`tests/golden/stats.json` with tolerances (mean/stddev ±3.0,
block-hash Hamming distance ≤ 10) that absorb driver/encoder
noise while still failing on material visual changes.

Update procedure, only when a change *intentionally* changes
pixels:

1. Render the affected frames (CI artifacts or locally).
2. **Inspect the frames visually.** Statistics are not a
   substitute for looking at the image — a wrong-but-plausible
   frame must not become the new golden.
3. Run `rustmotion frame-stats <png>` for each golden frame and
   update `tests/golden/stats.json` with the measured values.
4. Land the stats update in the same commit as the intentional
   pixel change, and say in the commit/PR what changed visually
   and that you inspected it.

Never update golden stats just to make a red CI green. If the
numbers moved and you did not intend a visual change, that is a
bug to find, not a baseline to move. Do not widen tolerances to
absorb a real change either.

## What not to commit

- **No rendered frames, MP4s, or screenshots.** Render output
  belongs in CI artifacts or shared out-of-band, not in git
  history. (`.gitignore` already covers `*.png`/`*.mp4` outside
  example assets and editor icons/fonts — do not force-add
  around it.)
- No secrets, tokens, or credentials, in code, workflows, or
  logs. Workflows run with a read-only token and no secrets;
  keep it that way.
- No build output (`target/`, `editor/dist/`,
  `editor/node_modules/`).

## Licensed assets only, with attribution

Only commit assets you have the right to redistribute, under a
license compatible with this MIT project, with attribution
recorded next to the asset:

- Example model assets carry a `LICENSE.md` beside them (the
  Khronos Fox is CC0 model + CC BY 4.0 rig/animation — keep that
  attribution intact).
- Bundled fonts are OFL Noto Sans + Noto Sans Bengali with
  `LICENSE-noto.txt` kept beside them in both
  `crates/rm-compositor/assets/fonts/` and `editor/public/fonts/`.
  New fonts must be OFL (or equivalent) and embedded locally —
  no CDN or Google Fonts links.
- Placeholder/example audio must be labeled as such (the
  fox-dialogue audio is procedurally generated tones, generated
  by `scripts/generate_example_audio.py` — not voice acting).
- If you cannot state an asset's license and source, do not
  commit it.

## Pull requests

- Small, reviewable changes; one concern per PR. Note unrelated
  rot you find instead of drive-by rewriting it.
- Say what changed, how CI verified it (run link/verdict), and
  what remains unverified — especially anything needing a real
  GPU or a real display, which CI cannot prove.
- Format or behavior changes update the matching doc in the same
  PR ([PROJECT_FORMAT.md](PROJECT_FORMAT.md),
  [CLI_REFERENCE.md](CLI_REFERENCE.md), …) and
  [../CHANGELOG.md](../CHANGELOG.md) under Unreleased.
- GitHub Actions renders are proof/preview of this repo's own
  examples — do not add workflows that use hosted runners as a
  general production render farm (see
  [GITHUB_ACTIONS.md](GITHUB_ACTIONS.md)).
