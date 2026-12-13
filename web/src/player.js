// @rustmotion/web/player — embeddable player UI on top of the runtime.
//
// createPlayer(container, opts) returns synchronously:
//   { ready: Promise<runtime>, runtime: () => runtimeOrNull,
//     play(), pause(), seek(frame), setParameter(name, value),
//     snapshot(), dispose(), element }
//
// opts: everything createRuntime accepts, plus:
//   projectUrl | project   project to load immediately
//   allowedOrigins         origins allowed to control via postMessage
//                          (default: same-origin only)
//   parentOrigin           target origin for events posted to the parent
//   postFrameEvents        also post per-frame events to the parent
//   controls               set false to hide the control bar
//
// iframe protocol:
//   parent -> player: { type: "rustmotion:control",
//                       action: "play"|"pause"|"seek"|"setParameter"|"getState",
//                       frame?, seconds?, name?, value? }
//   player -> parent: { type: "rustmotion:event", event, data }

import { createRuntime, parseDeepLink, RustMotionError } from "./rustmotion.js";

export { parseDeepLink };

/**
 * Validate a postMessage origin. allowedOrigins empty/undefined means
 * same-origin only. "*" allows any origin (explicit opt-in; the caller
 * still only accepts well-formed rustmotion:control messages).
 */
export function validateMessageOrigin(origin, allowedOrigins, selfOrigin) {
  if (!origin || origin === "null") return false;
  if (selfOrigin && origin === selfOrigin) return true;
  if (!allowedOrigins || allowedOrigins.length === 0) return false;
  if (allowedOrigins.includes("*")) return true;
  return allowedOrigins.includes(origin);
}

/** Seconds -> "m:ss" (or "h:mm:ss" past an hour). */
export function formatTime(seconds) {
  const total = Math.max(0, Math.floor(seconds || 0));
  const s = total % 60;
  const m = Math.floor(total / 60) % 60;
  const h = Math.floor(total / 3600);
  const ss = String(s).padStart(2, "0");
  if (h > 0) return h + ":" + String(m).padStart(2, "0") + ":" + ss;
  return m + ":" + ss;
}

function escapeAttr(value) {
  return String(value)
    .replace(/&/g, "&amp;")
    .replace(/"/g, "&quot;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

/** Generate iframe embed code for a hosted player page. */
export function embedCode({ src, width = 960, height = 540, title = "RustMotion player" } = {}) {
  if (!src) throw new RustMotionError("EMBED_NO_SRC", "embedCode requires a src URL");
  return (
    '<iframe src="' + escapeAttr(src) + '"' +
    ' width="' + escapeAttr(width) + '"' +
    ' height="' + escapeAttr(height) + '"' +
    ' title="' + escapeAttr(title) + '"' +
    ' style="border:0;max-width:100%;aspect-ratio:' + escapeAttr(width) + "/" + escapeAttr(height) + '"' +
    ' allow="fullscreen" allowfullscreen loading="lazy"' +
    ' referrerpolicy="strict-origin-when-cross-origin"></iframe>'
  );
}

const STYLE_ID = "rustmotion-player-styles";
const CSS = [
  ".rm-player{position:relative;display:flex;flex-direction:column;background:#000;color:#fff;",
  "font:14px/1.4 'Noto Sans Bengali',system-ui,sans-serif;border-radius:8px;overflow:hidden}",
  ".rm-stage{position:relative;flex:1;min-height:0}",
  ".rm-stage canvas{display:block;width:100%;height:100%;outline-offset:-2px}",
  ".rm-caption{position:absolute;left:50%;bottom:4%;transform:translateX(-50%);max-width:90%;",
  "padding:.25em .7em;background:rgba(0,0,0,.7);border-radius:4px;font-weight:600;text-align:center;",
  "pointer-events:none}",
  ".rm-caption[hidden]{display:none}",
  ".rm-controls{display:flex;align-items:center;gap:.5rem;padding:.45rem .6rem;background:#111;flex-wrap:wrap}",
  ".rm-controls button,.rm-controls select{background:#222;color:#fff;border:1px solid #444;",
  "border-radius:4px;padding:.35rem .6rem;cursor:pointer;min-height:36px}",
  ".rm-controls button[aria-pressed=\"true\"]{background:#2b5ea7;border-color:#2b5ea7}",
  ".rm-controls input[type=range]{flex:1;min-width:80px;accent-color:#2b5ea7;height:36px}",
  ".rm-time{font-variant-numeric:tabular-nums;white-space:nowrap}",
  ".rm-error{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;",
  "padding:1rem;text-align:center;background:rgba(0,0,0,.85)}",
].join("\n");

function ensureStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_ID)) return;
  const style = document.createElement("style");
  style.id = STYLE_ID;
  style.textContent = CSS;
  document.head.appendChild(style);
}

export function createPlayer(container, opts = {}) {
  if (!container || typeof container.appendChild !== "function") {
    throw new RustMotionError("NO_CONTAINER", "createPlayer requires a container element");
  }
  ensureStyles();

  const element = document.createElement("div");
  element.className = "rm-player";
  const stage = document.createElement("div");
  stage.className = "rm-stage";
  const canvas = document.createElement("canvas");
  canvas.width = opts.width || 960;
  canvas.height = opts.height || 540;
  const caption = document.createElement("div");
  caption.className = "rm-caption";
  caption.setAttribute("aria-live", "polite");
  caption.hidden = true;
  stage.append(canvas, caption);

  const controls = document.createElement("div");
  controls.className = "rm-controls";
  const playButton = document.createElement("button");
  playButton.type = "button";
  playButton.textContent = "Play";
  playButton.setAttribute("aria-label", "Play");
  const seekSlider = document.createElement("input");
  seekSlider.type = "range";
  seekSlider.min = "0";
  seekSlider.max = "0";
  seekSlider.step = "1";
  seekSlider.value = "0";
  seekSlider.setAttribute("aria-label", "Seek");
  const timeDisplay = document.createElement("span");
  timeDisplay.className = "rm-time";
  timeDisplay.textContent = "0:00 / 0:00";
  const captionsButton = document.createElement("button");
  captionsButton.type = "button";
  captionsButton.textContent = "CC";
  captionsButton.setAttribute("aria-label", "Toggle captions");
  captionsButton.setAttribute("aria-pressed", String(opts.captions !== false));
  const qualitySelect = document.createElement("select");
  qualitySelect.setAttribute("aria-label", "Quality");
  for (const q of ["auto", "low", "medium", "high"]) {
    const option = document.createElement("option");
    option.value = q;
    option.textContent = q[0].toUpperCase() + q.slice(1);
    qualitySelect.appendChild(option);
  }
  qualitySelect.value = opts.quality || "auto";
  const fullscreenButton = document.createElement("button");
  fullscreenButton.type = "button";
  fullscreenButton.textContent = "Fullscreen";
  fullscreenButton.setAttribute("aria-label", "Toggle fullscreen");
  controls.append(playButton, seekSlider, timeDisplay, captionsButton, qualitySelect, fullscreenButton);

  element.append(stage);
  if (opts.controls !== false) element.append(controls);
  container.appendChild(element);

  let runtime = null;
  let disposed = false;
  let captionsOn = opts.captions !== false;
  let durationFrames = 0;
  let fps = 30;
  let scrubbing = false;

  const selfOrigin = typeof location !== "undefined" ? location.origin : null;
  const parentTarget =
    opts.parentOrigin ||
    (opts.allowedOrigins && opts.allowedOrigins.find((o) => o !== "*")) ||
    "*";
  const postToParent = (event, data) => {
    if (typeof window === "undefined" || window.parent === window) return;
    window.parent.postMessage({ type: "rustmotion:event", event, data }, parentTarget);
  };

  function updateTime(frame) {
    timeDisplay.textContent =
      formatTime(fps ? frame / fps : 0) + " / " + formatTime(fps ? durationFrames / fps : 0);
    if (!scrubbing) seekSlider.value = String(frame);
  }

  function updateCaption(subtitle) {
    const text = subtitle && subtitle.text ? subtitle.text : null;
    caption.textContent = text || "";
    caption.hidden = !captionsOn || !text;
  }

  const ready = (async () => {
    runtime = await createRuntime({
      ...opts,
      canvas,
      // The player renders captions in the DOM overlay; the runtime's
      // burned-in subtitle would double up.
      captions: false,
      onEvent: (event, data) => {
        if (typeof opts.onEvent === "function") opts.onEvent(event, data);
        if (event === "loaded") {
          durationFrames = data.project.duration_frames || 0;
          fps = data.project.fps || 30;
          seekSlider.max = String(Math.max(0, durationFrames - 1));
          updateTime(0);
        } else if (event === "frame") {
          updateTime(data.frame);
          updateCaption(data.data ? data.data.subtitle : null);
        } else if (event === "play") {
          playButton.textContent = "Pause";
          playButton.setAttribute("aria-label", "Pause");
        } else if (event === "pause" || event === "ended") {
          playButton.textContent = "Play";
          playButton.setAttribute("aria-label", "Play");
        }
        if (event !== "frame" || opts.postFrameEvents) {
          const light =
            event === "frame"
              ? { frame: data.frame, subtitle: data.data ? data.data.subtitle : null }
              : event === "loaded"
                ? { name: data.project.name, duration_frames: durationFrames, fps }
                : data;
          postToParent(event, light);
        }
      },
    });
    const project = opts.projectUrl || opts.project;
    if (project) {
      // loadProject seeks to the deep-link frame or 0, so at least one
      // frame is rendered without requiring play.
      await runtime.loadProject(project);
    }
    postToParent("ready", { tier: runtime.tier });
    return runtime;
  })();
  ready.catch((error) => {
    const box = document.createElement("div");
    box.className = "rm-error";
    box.setAttribute("role", "alert");
    box.textContent = "RustMotion failed to load: " + (error.message || error);
    stage.appendChild(box);
    postToParent("error", { code: error.code || "LOAD_ERROR", message: error.message || String(error) });
  });

  // --- controls wiring ------------------------------------------------------
  const togglePlay = () => {
    if (!runtime) return;
    if (runtime.playing) runtime.pause();
    else runtime.play();
  };
  playButton.addEventListener("click", togglePlay);
  seekSlider.addEventListener("input", () => {
    scrubbing = true;
    if (runtime) runtime.seek(Number(seekSlider.value));
  });
  seekSlider.addEventListener("change", () => { scrubbing = false; });
  captionsButton.addEventListener("click", () => {
    captionsOn = !captionsOn;
    captionsButton.setAttribute("aria-pressed", String(captionsOn));
    if (runtime) {
      // DOM overlay only: forwarding captions.enabled to the runtime would
      // also enable its burned-in subtitle and double up. The core keeps
      // emitting subtitle data either way.
      const data = runtime.evaluate(runtime.frame);
      updateCaption(data.subtitle);
    }
  });
  qualitySelect.addEventListener("change", () => {
    if (runtime) runtime.setParameter("quality", qualitySelect.value);
  });
  fullscreenButton.addEventListener("click", () => {
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    else if (element.requestFullscreen) element.requestFullscreen().catch(() => {});
  });

  const onKeyDown = (event) => {
    const target = event.target;
    const tag = target && target.tagName;
    if (tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") return;
    if (!runtime) return;
    if (event.key === " " || event.key === "k") {
      // Canvas handles space itself when focused; avoid double toggling.
      if (target === canvas) return;
      event.preventDefault();
      togglePlay();
    } else if (event.key === "ArrowRight") {
      runtime.seek(runtime.frame + (event.shiftKey ? 10 : 1));
    } else if (event.key === "ArrowLeft") {
      runtime.seek(runtime.frame - (event.shiftKey ? 10 : 1));
    } else if (event.key === "f") {
      fullscreenButton.click();
    } else if (event.key === "c") {
      captionsButton.click();
    }
  };
  element.addEventListener("keydown", onKeyDown);

  // --- postMessage control protocol -------------------------------------------
  const onMessage = (event) => {
    if (!validateMessageOrigin(event.origin, opts.allowedOrigins, selfOrigin)) return;
    const message = event.data || {};
    if (message.type !== "rustmotion:control" || !runtime) return;
    try {
      if (message.action === "play") runtime.play();
      else if (message.action === "pause") runtime.pause();
      else if (message.action === "seek") {
        if (typeof message.seconds === "number") runtime.seekSeconds(message.seconds);
        else runtime.seek(Number(message.frame) || 0);
      } else if (message.action === "setParameter") {
        runtime.setParameter(message.name, message.value);
      } else if (message.action === "getState") {
        postToParent("state", runtime.getState());
      }
    } catch (error) {
      postToParent("error", { code: error.code || "CONTROL_ERROR", message: error.message });
    }
  };
  if (typeof window !== "undefined") window.addEventListener("message", onMessage);

  return {
    ready,
    runtime: () => runtime,
    element,
    play() { if (runtime) runtime.play(); },
    pause() { if (runtime) runtime.pause(); },
    seek(frame) { if (runtime) runtime.seek(frame); },
    setParameter(name, value) { if (runtime) runtime.setParameter(name, value); },
    async snapshot() {
      const rt = runtime || (await ready);
      return rt.snapshot();
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      element.removeEventListener("keydown", onKeyDown);
      if (typeof window !== "undefined") window.removeEventListener("message", onMessage);
      if (runtime) runtime.dispose();
      element.remove();
    },
  };
}
