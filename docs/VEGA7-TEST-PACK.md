# Vega 7 / Real-Display Test Pack

Ekta command chalalei hobe. Script ta tomar PC-te (Ryzen 5 PRO
5650G, Vega 7) real GPU diye render + benchmark + editor launch
check kore, sob result ekta zip-e sajiye dey. Zip ta ferot
pathalei hardware-blocked cell gulo close korar evidence pawa
jabe. Kono quality komano hobe na — authored resolution, authored
quality, software (llvmpipe) adapter kokhonoi na.

One command. The script renders and benchmarks on your real GPU,
checks the editor launch on your real display, and bundles
everything into one zip. Send the zip back and it becomes the
evidence for the hardware-blocked cells. No quality reduction
anywhere: authored resolution, authored quality, never the
software (llvmpipe) adapter.

Script: `scripts/vega7-test-pack.sh` — `--help` and `--dry-run`
print the exact plan without doing anything.

## Age ja lagbe / Prerequisites

- Rust (rustup), Node 24, FFmpeg — editor/render er jonno.
  Rust (rustup), Node 24, FFmpeg.
- Vulkan driver (RADV, Mesa) — tomar PC-te already verified.
  `vulkaninfo` thakle valo (`sudo apt install vulkan-tools`),
  na thakle script SKIP likhe egiye jabe, fail korbe na.
  Optional tools (`vainfo`, `glxinfo`, `gnome-screenshot`,
  `zip`) are used if present and skipped if not.
- Editor er system library (na thakle script exact apt command
  summary-te likhe dibe):
  Editor system libraries (the script prints the exact apt
  command in the summary if they are missing):

```sh
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev
```

- Desktop session theke chalao (DISPLAY/WAYLAND lagbe editor
  check er jonno). SSH/headless hole `--skip-editor` dao.
  Run from the desktop session; use `--skip-editor` headless.
- RAM cap: script nijei `--workers 2 --memory-budget-mb 4096`
  cap diye chalay (6.7 GiB er pray 60%), step gulo ekta ekta
  kore chole, PC hang hobe na. GPU load o sequential render-e
  bounded. The script self-caps memory/workers and runs steps
  sequentially; it will not hang the PC.

## Exact command / Chalano

```sh
cd ~/rustmotion-studio        # tomar clone er path
git fetch origin
git checkout prep/vega-pack   # coordinator merge korle main-ei thakbe
chmod +x scripts/vega7-test-pack.sh
./scripts/vega7-test-pack.sh
```

Prothom bar release build + editor compile-e somoy lagbe
(machine onujayi 15–40 minute hote pare, beshir bhag tai build).
Porer bar onek fast. Majhe editor window khulbe — dekho,
`projects/examples/fox-dialogue` open kore timeline scrub koro.
Script nijei screenshot niye editor bondho kore dibe. Editor
window aste deri hole (first compile) wait barano jay:

First run includes the release build and the editor compile
(roughly 15–40 minutes depending on the machine, mostly build);
later runs are much faster. The editor window opens mid-run —
look at it, open `projects/examples/fox-dialogue`, scrub the
timeline. The script screenshots it and closes it. If the window
is slow to appear on first compile, raise the wait:

```sh
RM_VEGA_EDITOR_WAIT_S=600 ./scripts/vega7-test-pack.sh
./scripts/vega7-test-pack.sh --no-build      # build skip, binary thakle
./scripts/vega7-test-pack.sh --skip-editor   # editor check chara
./scripts/vega7-test-pack.sh --dry-run       # sudhu plan dekha
```

## Script ja ja kore / What it captures

1. **environment** — OS, CPU, RAM, display, `vulkaninfo`,
   `vainfo`, `glxinfo`, tool versions, git commit.
2. **build** — `cargo build --release -p rm-cli`, timed.
3. **adapter** — `rustmotion renderer capabilities`: selected
   adapter, driver, limits, sob candidate + score. Software
   adapter (llvmpipe/lavapipe) select hole FAIL likhbe — mane
   RADV driver session-e pachche na, seta age thik korte hobe.
4. **bench** — `rustmotion renderer bench`: 4 case (10 / 100 /
   500 / 2000 object), ms/frame, hash stability, parallel ==
   sequential proof. Egulo-i real Vega 7 number.
5. **render** — `render-quality-showcase` (640×360),
   `material-studio` (960×540), `animation-showcase` (960×540):
   protteke 60 frame authored resolution-e, `verify-frames`
   (non-blank + motion), sample frame (0/mid/last) + frame-stats,
   render manifest (adapter + effective limits soho), wall fps.
6. **preview** — `character-showcase`, `fox-dialogue`,
   `scene-graph-showcase`, `sim-showcase` er ekta kore still +
   frame-stats.
7. **export** — `render-quality-showcase` full MP4,
   `--quality high`, ffprobe report soho.
8. **editor** — prerequisite check, `npm ci` (lagle), Tauri
   editor launch, screenshot (tool thakle), close.
9. **bundle** — `summary.txt` (step PASS/FAIL, adapter, bench
   table) + sob log/JSON/sample/MP4/screenshot ek zip-e:
   `rustmotion-vega7-results-<timestamp>.zip` repo root-e
   (ba `--out DIR` dile sekhane). Script sheshe exact path,
   size ar sha256 print kore.

## Editor visual checklist / Chokhe ja dekhbe

Script sudhu launch + screenshot nite pare; look er verdict
tomar chokh. Editor khulle egulo dekhe bolo konta thik, konta
na (number diye reply dilei hobe):

The script can only launch and screenshot; the look verdict is
your eyes. When the editor opens, check these and reply by
number:

1. Window khuleche, layout bhanga na, text pora jay.
   Window opens, layout intact, text readable.
2. `fox-dialogue` open hoy, viewport-e **real rendered frame**
   dekha jay (schematic/blank na), adapter name-e Vega/RADV
   bojha jay.
   Project opens, viewport shows a real rendered frame (not
   schematic/blank), adapter name reads as the Vega/RADV GPU.
3. Timeline scrub korle frame bodlay, play dile chole, space
   play/pause, arrow key frame step kore.
   Scrubbing changes the frame; play runs; space and arrows work.
4. Bangla subtitle thikmoto render hoy (fox-dialogue), font
   bhanga na. Bangla subtitles render correctly.
5. Inspector-e ekta edit (jemon camera fov ba layer opacity)
   kaj kore, ctrl+z undo hoy.
   An inspector edit applies and ctrl+z undoes it.
6. Material/lighting look: gold/metal sphere-e dotted artifact
   ache kina, emissive cube pray-kalo kina, transmission/glass
   thik lage kina (Wave 11 open flaw gulo real GPU-te kemon).
   Known Wave 11 flaws on the real GPU: dotted gold sphere,
   near-black emissive cube, transmission quality.
7. Character/fox texture: grey (texture chara) naki textured
   (Wave 18 open flaw). Fox textured or grey?
8. Gizmo handle drag kore object nore kina (Wave 16: math
   tested, handle wiring open chilo).
   Does dragging a gizmo handle move the object?
9. Playback/scrub smooth kina, frame drop chokhe pore kina,
   PC gorom/fan loud hoy kina.
   Playback smoothness, visible frame drops, heat/fan noise.
10. Editor bondho korar por hang/crash kichu hoyeche kina.
    Any hang or crash on close.

## Ki ferot pathabe / What to send back

- **Zip ta puro** (`rustmotion-vega7-results-*.zip`). Pathanor
  age chaile `summary.txt` khule dekhe nite paro — zip-e system
  info ache (OS/CPU/driver version), password/secret kichu nai,
  hostname/username record kora hoy na.
  The whole zip. Peek at `summary.txt` first if you like; it
  holds system/driver info, no secrets, no hostname/username.
- Editor checklist er verdict (uporer 1–10, konta pass/fail).
  Your editor checklist verdicts (1–10 above).
- Script screenshot nite na parle (summary-te SKIP thakbe)
  nijer neya editor screenshot ekta.
  A manual editor screenshot if the pack could not capture one.
- Render sample/MP4 dekhe look niye motamot — golden verdict
  tomar. Your look verdict on the samples/MP4.

## Kon cell close hobe / Cells this evidence closes

Zip + tomar verdict ele coordinator egulo count korte parbe
(evidence pack theke, verdict tomar):

With the zip and your verdicts, the coordinator can count:

| Cell | Evidence in the zip |
| --- | --- |
| RM-4912, RM-4962 (C19/C20 D12 hardware) | Real-GPU bench + render timings; software numbers were rejected for these |
| RM-0733 (benchmark-derived default adapter) | Candidate list + scores + bench on the Vega 7 |
| RM-0665 (GPU worker pools: device labels, driver, benchmark suitability) | Adapter/driver identity + measured bench |
| RM-0648 (hardware-accelerated display preview) | Editor launch + screenshot on the real display |
| RM-0750 (measured baselines, hardware assumptions) | Bench ms/frame + render fps at authored quality |
| RM-1846 (3D production acceptance benchmark) | Showcase renders + bench + export timing |
| RM-1349 / RM-1595 (acceptance scene) | Showcase frames/MP4 for your verdict |
| RM-0249 / RM-1296 (golden images) | Sample frames + frame-stats for your verdict |
| RM-1540 (golden viewport screenshots) | Editor screenshot |
| RM-1822 (editor frame-time budgets) | Editor run + your smoothness verdict (item 9) |
| D23 goldens (sampled) | Sample frames judged by you, bound to frame-stats hashes |

Ja close hobe **na** ei pack diye: F16/F18 XR/streaming cell
(RM-7762/RM-7862 D12 shoho) — XR device lagbe; D47 signing/tag
— tomar alada decision; WebGPU presentation (RM-7081) — browser
run lagbe, native Vulkan diye hobe na.

Not closed by this pack: F16/F18 XR/streaming cells (including
RM-7762/RM-7862) need an XR device; D47 signing/tag is your
separate decision; RM-7081 WebGPU presentation needs a browser
run, not native Vulkan.

## Somossa hole / Troubleshooting

- **adapter-kind FAIL (llvmpipe)** — session GPU pachche na.
  `vulkaninfo --summary` diye dekho RADV device ache kina;
  `mesa-vulkan-drivers` install ache kina check koro. Desktop
  session theke chalao, SSH diye na.
  The session cannot see the GPU; check RADV in `vulkaninfo`,
  ensure `mesa-vulkan-drivers` is installed, run from desktop.
- **editor-prereqs FAIL** — summary-te deya apt command chaliye
  abar run koro (`--no-build` dile build skip hobe).
  Run the apt command from the summary, re-run with `--no-build`.
- **editor screenshot SKIP** — `sudo apt install
  gnome-screenshot` ba nije screenshot niye zip er sathe pathao.
- **Kono step FAIL holeo script theme jay na** — baki step chole,
  zip toiri hoy, summary-te FAIL + log path thake. Zip tai
  pathao, debug ekhan thekei hobe.
  A failed step never stops the pack; the zip still builds and
  the summary names the failing log. Send the zip anyway.
