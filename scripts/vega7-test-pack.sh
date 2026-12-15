#!/usr/bin/env bash
# vega7-test-pack.sh — one-command Vega 7 / real-display evidence pack.
#
# Runs on the production PC (Ryzen 5 PRO 5650G, Vega 7 iGPU, Ubuntu):
# environment capture, release build, adapter enumeration, renderer
# benchmark, showcase renders at authored resolution/quality (NO
# quality reduction, NO fallback/software adapter), frame stats,
# one high-quality MP4 export, and an editor launch check with a
# screenshot when a screenshot tool exists. Everything is bundled
# into ONE result zip with summary.txt at its root.
#
# Resource governance: steps run sequentially, the engine renders
# one frame in flight, and every render/preview/export call carries
# explicit caps (--workers 2 --memory-budget-mb 4096, roughly 60% of
# a 6.7 GiB machine). The `low-resource` profile is deliberately NOT
# used: its 1280x720 cap could silently become a quality ceiling.
# Explicit caps reject oversize work with an error instead.
#
# Usage: scripts/vega7-test-pack.sh [--help] [--dry-run]
#          [--out DIR] [--frames N] [--no-build] [--skip-editor]
# Guide: docs/VEGA7-TEST-PACK.md

set -u

OUT_DIR=""
FRAMES=60
DO_BUILD=1
DO_EDITOR=1
DRY_RUN=0
WORKERS=2
MEMORY_BUDGET_MB=4096
EDITOR_WAIT_S="${RM_VEGA_EDITOR_WAIT_S:-180}"

usage() {
    cat <<'EOF'
vega7-test-pack.sh — Vega 7 / real-display evidence pack (one command)

Usage:
  scripts/vega7-test-pack.sh [options]

Options:
  --help          Show this help and exit.
  --dry-run       Print the exact plan (steps and commands) and exit.
                  Creates nothing, builds nothing. CI runs this path.
  --out DIR       Directory for the result zip (default: repo root).
  --frames N      Frames rendered per showcase project (default: 60).
  --no-build      Skip `cargo build --release -p rm-cli`; reuse
                  target/release/rustmotion if it already exists.
  --skip-editor   Skip the editor launch check (headless run).

Environment:
  RM_VEGA_EDITOR_WAIT_S   Seconds to wait for the editor window
                          before the screenshot (default: 180; the
                          first Tauri compile can take longer).

What it does, in order:
  1. environment   OS/CPU/RAM/display/Vulkan/VAAPI/tool versions
  2. build         cargo build --release -p rm-cli (timed)
  3. adapter       rustmotion renderer capabilities (real GPU only;
                   a software adapter is reported as FAIL)
  4. bench         rustmotion renderer bench (timed, JSON kept)
  5. render        3 showcase projects at authored resolution and
                   quality, verify-frames + frame-stats, samples kept
  6. preview       single-frame stills of 4 more examples + stats
  7. export        one --quality high MP4 + ffprobe report
  8. editor        prerequisite check, launch, screenshot, close
  9. bundle        summary.txt + everything into one result zip

Governance caps on every render call: --workers 2
--memory-budget-mb 4096. No resolution, profile, or quality
reduction anywhere; --force-fallback-adapter is never passed.
EOF
}

plan() {
    cat <<EOF
VEGA7 TEST PACK PLAN (dry-run: nothing is executed or created)
repo:        $(pwd)
frames:      $FRAMES per showcase project (0-$((FRAMES - 1)))
governance:  --workers $WORKERS --memory-budget-mb $MEMORY_BUDGET_MB (no quality reduction)
build:       $([ "$DO_BUILD" = 1 ] && echo "cargo build --release -p rm-cli" || echo "skipped (--no-build)")
editor:      $([ "$DO_EDITOR" = 1 ] && echo "launch check + screenshot if a tool exists" || echo "skipped (--skip-editor)")
output zip:  ${OUT_DIR:-<repo root>}/rustmotion-vega7-results-<timestamp>.zip

steps:
  1. environment  uname, os-release, lscpu, free, df, display vars,
                  vulkaninfo --summary, vainfo, glxinfo -B, sensors,
                  cargo/rustc/node/npm/ffmpeg/ffprobe versions, git rev
  2. build        cargo build --release -p rm-cli
  3. adapter      rustmotion renderer capabilities
                  RUSTMOTION_BACKEND=Vulkan rustmotion renderer capabilities
  4. bench        rustmotion renderer bench --output bench.json
  5. render       for render-quality-showcase material-studio animation-showcase:
                    rustmotion validate <project>
                    rustmotion render <project> --frames 0-$((FRAMES - 1)) --output <dir> \\
                      --workers $WORKERS --memory-budget-mb $MEMORY_BUDGET_MB
                    rustmotion verify-frames <dir> --expect-count $FRAMES --width W --height H
                    rustmotion frame-stats <sample frames>
  6. preview      character-showcase, fox-dialogue, scene-graph-showcase,
                  sim-showcase: rustmotion preview + frame-stats
  7. export       rustmotion export render-quality-showcase --quality high
                  ffprobe on the MP4
  8. editor       pkg-config webkit2gtk-4.1 check, npm ci if needed,
                  npm --prefix editor run tauri dev (background),
                  wait, screenshot (gnome-screenshot/scrot/grim/import),
                  close the editor
  9. bundle       summary.txt + logs/JSON/samples/MP4/screenshot -> one zip
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --help|-h) usage; exit 0 ;;
        --dry-run) DRY_RUN=1; shift ;;
        --out) [ $# -ge 2 ] || { echo "--out needs a directory" >&2; exit 2; }
               OUT_DIR="$2"; shift 2 ;;
        --frames) [ $# -ge 2 ] || { echo "--frames needs a number" >&2; exit 2; }
               FRAMES="$2"; shift 2 ;;
        --no-build) DO_BUILD=0; shift ;;
        --skip-editor) DO_EDITOR=0; shift ;;
        *) echo "unknown option: $1 (try --help)" >&2; exit 2 ;;
    esac
done

case "$FRAMES" in
    ''|*[!0-9]*) echo "--frames must be a positive integer" >&2; exit 2 ;;
esac
[ "$FRAMES" -ge 2 ] || { echo "--frames must be at least 2" >&2; exit 2; }

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT" || exit 1

if [ "$DRY_RUN" = 1 ]; then
    plan
    exit 0
fi

# ---------------------------------------------------------------- setup
STAMP="$(date +%Y%m%d-%H%M%S)"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/rustmotion-vega7-$STAMP-XXXXXX")"
RESULTS="$WORK/results"
mkdir -p "$RESULTS/logs" "$RESULTS/samples" "$RESULTS/previews"
TSV="$RESULTS/results.tsv"
: > "$TSV"
BIN="$REPO_ROOT/target/release/rustmotion"
FAILURES=0

say() { printf '%s\n' "$*"; }
record() { # step status detail
    printf '%s\t%s\t%s\n' "$1" "$2" "$3" >> "$TSV"
    say "[$2] $1 — $3"
    [ "$2" = "FAIL" ] && FAILURES=$((FAILURES + 1))
    return 0
}
now() { date +%s.%N; }
elapsed() { awk -v a="$1" -v b="$2" 'BEGIN { printf "%.2f", b - a }'; }
have() { command -v "$1" >/dev/null 2>&1; }

# run_timed <step> <logfile> <timeout_s> <cmd...>
# Records PASS/FAIL with wall seconds; returns the command's status.
run_timed() {
    step="$1"; log="$2"; limit="$3"; shift 3
    start="$(now)"
    if have timeout; then
        timeout --signal=TERM "$limit" "$@" >"$log" 2>&1
    else
        "$@" >"$log" 2>&1
    fi
    rc=$?
    dur="$(elapsed "$start" "$(now)")"
    if [ "$rc" = 0 ]; then
        record "$step" PASS "${dur}s — $*"
    else
        record "$step" FAIL "exit $rc after ${dur}s — $* (see logs/$(basename "$log"))"
    fi
    LAST_DUR="$dur"
    return "$rc"
}

say "RustMotion Vega 7 test pack — $STAMP"
say "repo: $REPO_ROOT"
say "work dir: $WORK (kept; the zip is the deliverable)"
say "caps: --workers $WORKERS --memory-budget-mb $MEMORY_BUDGET_MB, sequential steps, authored quality"
say ""

# ------------------------------------------------------- 1. environment
ENV_LOG="$RESULTS/logs/environment.txt"
{
    echo "timestamp: $(date -Is)"
    echo "--- uname"; uname -a
    echo "--- os-release"; cat /etc/os-release 2>/dev/null
    echo "--- cpu"; lscpu 2>/dev/null | grep -E 'Model name|^CPU\(s\)|Thread|Core' || true
    echo "--- memory"; free -h 2>/dev/null || true
    echo "--- disk (repo)"; df -h "$REPO_ROOT" 2>/dev/null || true
    echo "--- display"; echo "DISPLAY=${DISPLAY:-<unset>} WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-<unset>} XDG_SESSION_TYPE=${XDG_SESSION_TYPE:-<unset>}"
    echo "--- drm devices"; ls /dev/dri 2>/dev/null || echo "no /dev/dri"
    echo "--- git"; git rev-parse HEAD 2>/dev/null; git branch --show-current 2>/dev/null; git status --porcelain 2>/dev/null | head -20
    for tool in cargo rustc node npm ffmpeg ffprobe zip python3; do
        if have "$tool"; then echo "--- $tool"; "$tool" --version 2>&1 | head -2
        else echo "--- $tool: NOT FOUND"; fi
    done
    if have vulkaninfo; then echo "--- vulkaninfo --summary"; vulkaninfo --summary 2>&1 | head -60
    else echo "--- vulkaninfo: NOT FOUND (apt install vulkan-tools)"; fi
    if have vainfo; then echo "--- vainfo"; vainfo 2>&1 | head -30
    else echo "--- vainfo: NOT FOUND (apt install vainfo)"; fi
    if have glxinfo; then echo "--- glxinfo -B"; glxinfo -B 2>&1 | head -20
    else echo "--- glxinfo: NOT FOUND (apt install mesa-utils)"; fi
    if have sensors; then echo "--- sensors"; sensors 2>&1 | head -30
    else echo "--- sensors: NOT FOUND (optional)"; fi
} > "$ENV_LOG" 2>&1
record environment PASS "captured to logs/environment.txt"
if [ ! -e /dev/dri ]; then
    record gpu-device FAIL "/dev/dri missing — no GPU device visible to this session"
fi

# ------------------------------------------------------------- 2. build
if [ "$DO_BUILD" = 1 ]; then
    if have cargo; then
        run_timed build "$RESULTS/logs/build.log" 3600 \
            cargo build --release -p rm-cli || true
    else
        record build FAIL "cargo not found — install Rust (rustup) first"
    fi
else
    record build SKIP "--no-build given"
fi
if [ ! -x "$BIN" ]; then
    record binary FAIL "$BIN missing — later steps cannot run"
    say ""
    say "Cannot continue without the rustmotion binary."
else
    record binary PASS "$("$BIN" --version 2>/dev/null | head -1)"

    # ----------------------------------------------------- 3. adapter
    if run_timed adapter "$RESULTS/adapter.json" 120 \
            "$BIN" renderer capabilities; then
        if grep -qiE 'llvmpipe|lavapipe|swiftshader' "$RESULTS/adapter.json"; then
            record adapter-kind FAIL "SOFTWARE adapter selected (llvmpipe/lavapipe) — this run proves nothing about the Vega 7; check the RADV Vulkan driver"
        else
            record adapter-kind PASS "hardware adapter selected (see adapter.json)"
        fi
    fi
    run_timed adapter-vulkan-override \
        "$RESULTS/adapter-vulkan.json" 120 \
        env RUSTMOTION_BACKEND=Vulkan "$BIN" renderer capabilities || true

    # ------------------------------------------------------- 4. bench
    run_timed bench "$RESULTS/logs/bench.log" 900 \
        "$BIN" renderer bench --output "$RESULTS/bench.json" || true

    # ------------------------------------------------------ 5. render
    # project:width:height (authored resolution — never overridden)
    for spec in "render-quality-showcase:640:360" \
                "material-studio:960:540" \
                "animation-showcase:960:540"; do
        proj="${spec%%:*}"; rest="${spec#*:}"
        w="${rest%%:*}"; h="${rest#*:}"
        dir="projects/examples/$proj"
        frames_dir="$WORK/frames-$proj"
        run_timed "validate-$proj" "$RESULTS/logs/validate-$proj.log" 300 \
            "$BIN" validate "$dir" || continue
        if run_timed "render-$proj" "$RESULTS/logs/render-$proj.log" 1800 \
                "$BIN" render "$dir" --frames "0-$((FRAMES - 1))" \
                --output "$frames_dir" \
                --workers "$WORKERS" --memory-budget-mb "$MEMORY_BUDGET_MB"; then
            fps="$(awk -v f="$FRAMES" -v d="$LAST_DUR" \
                'BEGIN { if (d > 0) printf "%.2f", f / d; else print "?" }')"
            record "render-$proj-fps" PASS "$FRAMES frames ${w}x${h} in ${LAST_DUR}s = $fps fps wall (incl. PNG write)"
            cp "$frames_dir/render-manifest.json" \
               "$RESULTS/render-manifest-$proj.json" 2>/dev/null || true
            run_timed "verify-$proj" "$RESULTS/logs/verify-$proj.log" 300 \
                "$BIN" verify-frames "$frames_dir" \
                --expect-count "$FRAMES" --width "$w" --height "$h" || true
            mid=$((FRAMES / 2)); last=$((FRAMES - 1))
            for f in 0 "$mid" "$last"; do
                name="$(printf 'frame_%06d.png' "$f")"
                if [ -f "$frames_dir/$name" ]; then
                    cp "$frames_dir/$name" "$RESULTS/samples/$proj-$name"
                    "$BIN" frame-stats "$frames_dir/$name" \
                        > "$RESULTS/samples/$proj-$name.stats.json" 2>&1 || true
                fi
            done
            record "samples-$proj" PASS "frames 0/$mid/$last + frame-stats kept in samples/"
        fi
    done

    # ----------------------------------------------------- 6. preview
    for spec in "character-showcase:90" "fox-dialogue:90" \
                "scene-graph-showcase:75" "sim-showcase:90"; do
        proj="${spec%%:*}"; frame="${spec#*:}"
        out="$RESULTS/previews/$proj-frame$frame.png"
        if run_timed "preview-$proj" "$RESULTS/logs/preview-$proj.log" 600 \
                "$BIN" preview "projects/examples/$proj" \
                --frame "$frame" --output "$out" \
                --workers "$WORKERS" --memory-budget-mb "$MEMORY_BUDGET_MB"; then
            "$BIN" frame-stats "$out" > "$out.stats.json" 2>&1 || true
        fi
    done

    # ------------------------------------------------------ 7. export
    if have ffmpeg && have ffprobe; then
        if run_timed export-mp4 "$RESULTS/logs/export.log" 1800 \
                "$BIN" export projects/examples/render-quality-showcase \
                --output "$RESULTS/render-quality-showcase.mp4" \
                --quality high \
                --workers "$WORKERS" --memory-budget-mb "$MEMORY_BUDGET_MB"; then
            ffprobe -v error -show_format -show_streams \
                "$RESULTS/render-quality-showcase.mp4" \
                > "$RESULTS/logs/ffprobe.txt" 2>&1 || true
            record export-probe PASS "ffprobe report in logs/ffprobe.txt"
        fi
    else
        record export-mp4 SKIP "ffmpeg/ffprobe not on PATH"
    fi
fi

# ---------------------------------------------------------- 8. editor
if [ "$DO_EDITOR" = 0 ]; then
    record editor SKIP "--skip-editor given"
elif [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
    record editor SKIP "no DISPLAY/WAYLAND_DISPLAY — run from the desktop session for the real-display check"
elif ! have npm; then
    record editor FAIL "npm not found — editor needs Node 24 (see docs/EDITOR.md)"
else
    if have pkg-config && pkg-config --exists webkit2gtk-4.1 2>/dev/null; then
        record editor-prereqs PASS "webkit2gtk-4.1 present"
    else
        record editor-prereqs FAIL "webkit2gtk-4.1 dev libraries missing — sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev"
    fi
    if [ ! -d editor/node_modules ]; then
        run_timed editor-npm-ci "$RESULTS/logs/editor-npm-ci.log" 1800 \
            npm --prefix editor ci || true
    fi
    say "Launching the editor — a window will open. Look at it, open"
    say "projects/examples/fox-dialogue, scrub the timeline. The pack"
    say "screenshots after up to ${EDITOR_WAIT_S}s and closes it."
    EDITOR_LOG="$RESULTS/logs/editor-launch.log"
    setsid npm --prefix editor run tauri dev >"$EDITOR_LOG" 2>&1 &
    editor_pid=$!
    waited=0; alive=0
    while [ "$waited" -lt "$EDITOR_WAIT_S" ]; do
        sleep 5; waited=$((waited + 5))
        if ! kill -0 "$editor_pid" 2>/dev/null; then break; fi
        # Tauri dev prints this once the app process is running.
        if grep -qiE 'running|watching|ready' "$EDITOR_LOG" 2>/dev/null \
           && [ "$waited" -ge 30 ]; then
            alive=1; break
        fi
    done
    if kill -0 "$editor_pid" 2>/dev/null; then alive=1; fi
    shot="$RESULTS/editor-screenshot.png"
    shot_ok=0
    if have gnome-screenshot; then
        gnome-screenshot -f "$shot" >/dev/null 2>&1 && shot_ok=1
    elif have scrot; then
        scrot "$shot" >/dev/null 2>&1 && shot_ok=1
    elif have grim; then
        grim "$shot" >/dev/null 2>&1 && shot_ok=1
    elif have import; then
        import -window root "$shot" >/dev/null 2>&1 && shot_ok=1
    fi
    if [ "$alive" = 1 ]; then
        record editor-launch PASS "editor process alive after ${waited}s (visual verdict is yours — see docs/VEGA7-TEST-PACK.md checklist)"
    else
        record editor-launch FAIL "editor exited early — see logs/editor-launch.log"
    fi
    if [ "$shot_ok" = 1 ] && [ -f "$shot" ]; then
        record editor-screenshot PASS "editor-screenshot.png captured"
    else
        record editor-screenshot SKIP "no screenshot tool (gnome-screenshot/scrot/grim/import) or capture failed — take one manually and send it with the zip"
    fi
    kill -TERM -- "-$editor_pid" 2>/dev/null || kill -TERM "$editor_pid" 2>/dev/null || true
    sleep 3
    kill -KILL -- "-$editor_pid" 2>/dev/null || true
fi

# --------------------------------------------------------- 9. summary
SUMMARY="$RESULTS/summary.txt"
{
    echo "RustMotion Vega 7 / real-display test pack — summary"
    echo "timestamp: $(date -Is)"
    echo "git: $(git rev-parse HEAD 2>/dev/null) ($(git branch --show-current 2>/dev/null))"
    echo "caps: --workers $WORKERS --memory-budget-mb $MEMORY_BUDGET_MB; authored resolution/quality; no fallback adapter"
    echo ""
    echo "== step results (step / status / detail) =="
    cat "$TSV"
    echo ""
    if have python3 && [ -f "$RESULTS/adapter.json" ]; then
        echo "== selected adapter =="
        python3 - "$RESULTS/adapter.json" <<'PY' 2>/dev/null || echo "(parse failed — see adapter.json)"
import json, sys
for line in open(sys.argv[1]):
    line = line.strip()
    if not line.startswith("{"):
        continue
    try:
        ev = json.loads(line)
    except ValueError:
        continue
    if ev.get("event") == "renderer.capabilities":
        print(json.dumps(ev.get("selected"), indent=2))
        print("tier:", ev.get("tier"))
        print("candidates:")
        for c in ev.get("candidates", []):
            print(" ", json.dumps(c))
PY
        echo ""
    fi
    if have python3 && [ -f "$RESULTS/bench.json" ]; then
        echo "== renderer bench (real adapter numbers) =="
        python3 - "$RESULTS/bench.json" <<'PY' 2>/dev/null || echo "(parse failed — see bench.json)"
import json, sys
rep = json.load(open(sys.argv[1]))
print("adapter:", json.dumps(rep.get("adapter", rep.get("adapter_info", "?"))))
for case in rep.get("cases", []):
    print("{name}: {ms:.2f} ms/frame ({w}x{h}, {f} frames, hash_stable={hs})".format(
        name=case.get("name"), ms=case.get("ms_per_frame", 0),
        w=case.get("width"), h=case.get("height"),
        f=case.get("frames"), hs=case.get("hash_stable")))
print("parallel_hash_matches_sequential:",
      rep.get("parallel_hash_matches_sequential"))
PY
        echo ""
    fi
    echo "== what to send back =="
    echo "This whole zip. Plus, in your message: editor visual verdict"
    echo "(checklist in docs/VEGA7-TEST-PACK.md), any step that looked"
    echo "wrong on screen, and a manual editor screenshot if the pack"
    echo "could not capture one."
    echo ""
    echo "failures: $FAILURES"
} > "$SUMMARY"

# ------------------------------------------------------------ 10. zip
OUT_DIR="${OUT_DIR:-$REPO_ROOT}"
mkdir -p "$OUT_DIR"
ZIP_PATH="$OUT_DIR/rustmotion-vega7-results-$STAMP.zip"
zip_ok=0
if have zip; then
    (cd "$WORK" && zip -qr "$ZIP_PATH" results) && zip_ok=1
elif have python3; then
    python3 - "$WORK" "$ZIP_PATH" <<'PY' && zip_ok=1
import os, sys, zipfile
root, out = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    for dirpath, _dirs, files in os.walk(os.path.join(root, "results")):
        for name in files:
            full = os.path.join(dirpath, name)
            z.write(full, os.path.relpath(full, root))
PY
fi

say ""
say "================================================================"
cat "$SUMMARY"
say "================================================================"
if [ "$zip_ok" = 1 ] && [ -f "$ZIP_PATH" ]; then
    say "RESULT ZIP: $ZIP_PATH"
    ls -lh "$ZIP_PATH"
    have sha256sum && sha256sum "$ZIP_PATH"
    say "Send this zip back. Work dir kept at: $WORK"
else
    record bundle FAIL "could not create zip (install zip or python3); results kept at $RESULTS"
    say "RESULTS DIR (zip failed): $RESULTS"
fi
[ "$FAILURES" = 0 ]
