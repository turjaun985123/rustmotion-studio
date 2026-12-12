import { useCallback, useEffect, useMemo, useRef, useState, type PointerEvent as ReactPointerEvent, type ReactNode } from "react";
import { bridge, isTauri } from "./bridge";
import { demoFoxInspect, demoProject } from "./demoProject";
import { applyEditDemo, History } from "./edits";
import {
  clampMove,
  clampTrim,
  frameToPx,
  frameToTimecode,
  gridCandidates,
  pxToFrame,
  rulerStep,
  snapFrame,
  type ClipSpan,
} from "./timeline";
import type {
  Edit,
  InspectReport,
  Project,
  Selection,
  SessionState,
  Transform,
  ValidationReport,
} from "./types";

type TrackId = "actions" | "camera" | "audio" | "dialogue" | "cues" | "layers" | "transitions";

interface TimelineClip {
  track: TrackId;
  index: number;
  start: number;
  duration: number;
  label: string;
  sub?: string;
  selection: Selection;
  draggable: boolean;
}

const TRACK_LABELS: Record<TrackId, string> = {
  actions: "Character actions",
  camera: "Camera",
  audio: "Audio",
  dialogue: "Dialogue / subtitles",
  cues: "Subtitle cues",
  layers: "Overlay layers",
  transitions: "Transitions",
};

function layerLabel(project: Project, index: number): string {
  const layer = project.layers[index];
  if ("Text" in layer.kind) return layer.kind.Text.text;
  if ("LowerThird" in layer.kind) return layer.kind.LowerThird.title;
  if ("Image" in layer.kind) return layer.kind.Image.asset;
  return layer.id;
}

function buildClips(project: Project): TimelineClip[] {
  const clips: TimelineClip[] = [];
  project.actions.forEach((a, index) =>
    clips.push({
      track: "actions",
      index,
      start: a.start_frame,
      duration: a.duration_frames,
      label: a.clip,
      sub: a.character,
      selection: { kind: "action", index },
      draggable: true,
    }),
  );
  if (project.camera_track) {
    const motion = Object.keys(project.camera_track.motion)[0] ?? "Camera";
    clips.push({
      track: "camera",
      index: 0,
      start: project.camera_track.start_frame,
      duration: project.camera_track.duration_frames ?? project.duration_frames,
      label: motion,
      sub: "preset (drag planned)",
      selection: { kind: "camera" },
      draggable: false,
    });
  }
  project.audio_clips.forEach((c, index) =>
    clips.push({
      track: "audio",
      index,
      start: c.start_frame,
      duration: c.duration_frames ?? Math.max(1, project.duration_frames - c.start_frame),
      label: c.id,
      sub: c.file,
      selection: { kind: "audio", index },
      draggable: true,
    }),
  );
  project.dialogue.forEach((d, index) =>
    clips.push({
      track: "dialogue",
      index,
      start: d.start_frame,
      duration: d.duration_frames,
      label: d.text,
      sub: `${d.language}${d.emotion ? ` · ${d.emotion}` : ""}`,
      selection: { kind: "dialogue", index },
      draggable: true,
    }),
  );
  project.subtitle_cues.forEach((c, index) =>
    clips.push({
      track: "cues",
      index,
      start: c.start_frame,
      duration: Math.max(1, c.end_frame - c.start_frame),
      label: c.text,
      sub: c.language,
      selection: { kind: "cue", index },
      draggable: true,
    }),
  );
  project.layers.forEach((l, index) =>
    clips.push({
      track: "layers",
      index,
      start: l.start_frame,
      duration: l.duration_frames,
      label: layerLabel(project, index),
      sub: l.id,
      selection: { kind: "layer", index },
      draggable: true,
    }),
  );
  project.transitions.forEach((t, index) =>
    clips.push({
      track: "transitions",
      index,
      start: t.start_frame,
      duration: t.duration_frames,
      label: t.kind,
      selection: { kind: "project" },
      draggable: false,
    }),
  );
  return clips;
}

function sameSelection(a: Selection, b: Selection): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

function NumField(props: {
  label: string;
  value: number;
  step?: number;
  onCommit: (value: number) => void;
}) {
  return (
    <label className="field">
      <span>{props.label}</span>
      <input
        type="number"
        step={props.step ?? 1}
        defaultValue={props.value}
        key={`${props.label}-${props.value}`}
        onBlur={(e) => {
          const v = Number(e.target.value);
          if (Number.isFinite(v) && v !== props.value) props.onCommit(v);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter") (e.target as HTMLInputElement).blur();
        }}
      />
    </label>
  );
}

function TextField(props: {
  label: string;
  value: string;
  multiline?: boolean;
  onCommit: (value: string) => void;
}) {
  const commit = (v: string) => {
    if (v !== props.value) props.onCommit(v);
  };
  return (
    <label className="field wide">
      <span>{props.label}</span>
      {props.multiline ? (
        <textarea
          defaultValue={props.value}
          key={`${props.label}-${props.value}`}
          rows={3}
          onBlur={(e) => commit(e.target.value)}
        />
      ) : (
        <input
          type="text"
          defaultValue={props.value}
          key={`${props.label}-${props.value}`}
          onBlur={(e) => commit(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") (e.target as HTMLInputElement).blur();
          }}
        />
      )}
    </label>
  );
}

export default function App() {
  const tauri = isTauri();
  const [project, setProject] = useState<Project>(demoProject);
  const [dirty, setDirty] = useState(false);
  const [canUndo, setCanUndo] = useState(false);
  const [canRedo, setCanRedo] = useState(false);
  const [validation, setValidation] = useState<ValidationReport | null>(null);
  const [projectDir, setProjectDir] = useState("");
  const [pathInput, setPathInput] = useState("projects/examples/fox-dialogue");
  const [playhead, setPlayhead] = useState(50);
  const [playing, setPlaying] = useState(false);
  const [selection, setSelection] = useState<Selection>({ kind: "dialogue", index: 0 });
  const [zoom, setZoom] = useState(2.2);
  const [snap, setSnap] = useState(true);
  const [locked, setLocked] = useState<Set<TrackId>>(new Set());
  const [hidden, setHidden] = useState<Set<TrackId>>(new Set());
  const [status, setStatus] = useState(
    tauri
      ? "Tauri mode: open a project directory to begin."
      : "Demo mode: bundled fox-dialogue data, edits apply in-memory. Open/save/export need the Tauri app.",
  );
  const [previewImg, setPreviewImg] = useState<string | null>(null);
  const [adapterName, setAdapterName] = useState("");
  const [inspect, setInspect] = useState<InspectReport | null>(null);
  const [exportOutput, setExportOutput] = useState("output/fox-dialogue.mp4");
  const [exportQuality, setExportQuality] = useState("standard");
  const [exportProgress, setExportProgress] = useState("");
  const [leftWidth, setLeftWidth] = useState(232);
  const [rightWidth, setRightWidth] = useState(304);
  const [timelineHeight, setTimelineHeight] = useState(324);
  const historyRef = useRef(new History());
  const previewBusy = useRef(false);

  const clips = useMemo(() => buildClips(project), [project]);
  const tracks = useMemo(() => {
    const order: TrackId[] = ["actions", "camera", "audio", "dialogue", "cues", "layers", "transitions"];
    return order.filter((t) => t !== "cues" || project.subtitle_cues.length > 0);
  }, [project]);

  const adoptState = useCallback((state: SessionState) => {
    setProject(state.project);
    setDirty(state.dirty);
    setCanUndo(state.can_undo);
    setCanRedo(state.can_redo);
    setValidation(state.validation);
    setProjectDir(state.project_dir);
    setPlayhead((f) => Math.min(f, Math.max(0, state.project.duration_frames - 1)));
  }, []);

  const fail = useCallback((e: unknown) => {
    setStatus(`Error: ${e instanceof Error ? e.message : String(e)}`);
  }, []);

  const apply = useCallback(
    async (edit: Edit) => {
      try {
        if (tauri) {
          adoptState(await bridge.applyEdit(edit));
        } else {
          const next = applyEditDemo(project, edit);
          historyRef.current.push(project);
          setProject(next);
          setDirty(true);
          setCanUndo(historyRef.current.canUndo);
          setCanRedo(historyRef.current.canRedo);
        }
        setPreviewImg(null);
        setStatus(`Applied ${edit.type}.`);
      } catch (e) {
        fail(e);
      }
    },
    [tauri, project, adoptState, fail],
  );

  const undo = useCallback(async () => {
    try {
      if (tauri) adoptState(await bridge.undo());
      else {
        const previous = historyRef.current.undo(project);
        if (previous) {
          setProject(previous);
          setCanUndo(historyRef.current.canUndo);
          setCanRedo(historyRef.current.canRedo);
        }
      }
      setPreviewImg(null);
    } catch (e) {
      fail(e);
    }
  }, [tauri, project, adoptState, fail]);

  const redo = useCallback(async () => {
    try {
      if (tauri) adoptState(await bridge.redo());
      else {
        const next = historyRef.current.redo(project);
        if (next) {
          setProject(next);
          setCanUndo(historyRef.current.canUndo);
          setCanRedo(historyRef.current.canRedo);
        }
      }
      setPreviewImg(null);
    } catch (e) {
      fail(e);
    }
  }, [tauri, project, adoptState, fail]);

  const save = useCallback(async () => {
    try {
      if (tauri) {
        adoptState(await bridge.saveProject());
        setStatus("Saved project.ron (atomic write).");
      } else {
        const blob = new Blob([JSON.stringify(project, null, 2)], { type: "application/json" });
        const url = URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;
        a.download = `${project.name}.json`;
        a.click();
        URL.revokeObjectURL(url);
        setDirty(false);
        setStatus("Demo save: downloaded project JSON (Tauri saves RON).");
      }
    } catch (e) {
      fail(e);
    }
  }, [tauri, project, adoptState, fail]);

  const requestPreview = useCallback(
    async (frame: number) => {
      if (!tauri || previewBusy.current) return;
      previewBusy.current = true;
      try {
        const preview = await bridge.previewFrame(frame);
        setPreviewImg(`data:image/png;base64,${preview.png_base64}`);
        setAdapterName(`${preview.adapter.name} (${preview.adapter.backend})`);
      } catch (e) {
        fail(e);
      } finally {
        previewBusy.current = false;
      }
    },
    [tauri, fail],
  );

  useEffect(() => {
    if (!playing) return;
    const timer = setInterval(() => {
      setPlayhead((f) => (f + 1) % Math.max(1, project.duration_frames));
    }, 1000 / Math.max(1, project.fps));
    return () => clearInterval(timer);
  }, [playing, project.fps, project.duration_frames]);

  useEffect(() => {
    if (tauri && playing) void requestPreview(playhead);
  }, [tauri, playing, playhead, requestPreview]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement;
      const typing = ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName);
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") {
        e.preventDefault();
        void (e.shiftKey ? redo() : undo());
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "y") {
        e.preventDefault();
        void redo();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        void save();
      } else if (!typing && e.key === " ") {
        e.preventDefault();
        setPlaying((p) => !p);
      } else if (!typing && e.key === "ArrowRight") {
        setPlayhead((f) => Math.min(project.duration_frames - 1, f + (e.shiftKey ? 10 : 1)));
      } else if (!typing && e.key === "ArrowLeft") {
        setPlayhead((f) => Math.max(0, f - (e.shiftKey ? 10 : 1)));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [undo, redo, save, project.duration_frames]);

  const openProject = async () => {
    if (!tauri) {
      setStatus("Demo mode: bundled fox-dialogue is already loaded; opening directories needs Tauri.");
      return;
    }
    try {
      adoptState(await bridge.openProject(pathInput));
      setPreviewImg(null);
      setStatus(`Opened ${pathInput}.`);
    } catch (e) {
      fail(e);
    }
  };

  const newProject = async () => {
    if (!tauri) {
      historyRef.current.clear();
      setProject(demoProject);
      setDirty(false);
      setCanUndo(false);
      setCanRedo(false);
      setStatus("Demo reset to bundled fox-dialogue.");
      return;
    }
    try {
      const name = pathInput.split("/").filter(Boolean).pop() ?? "my-film";
      adoptState(await bridge.createProject(pathInput, name));
      setStatus(`Created ${pathInput}.`);
    } catch (e) {
      fail(e);
    }
  };

  const validate = async () => {
    if (!tauri) {
      setStatus(
        `Demo validation: ${project.actions.length} actions, ${project.dialogue.length} dialogue lines, ${project.layers.length} layers (structural checks run in Rust).`,
      );
      return;
    }
    try {
      const state = await bridge.validateProject();
      adoptState(state);
      setStatus(
        state.validation.valid
          ? "Project valid (structure + assets)."
          : `Invalid: ${state.validation.errors.join("; ")}`,
      );
    } catch (e) {
      fail(e);
    }
  };

  const exportMp4 = async () => {
    if (!tauri) {
      setStatus("Demo mode: MP4 export needs the Tauri app (FFmpeg + renderer).");
      return;
    }
    let unlisten: (() => void) | undefined;
    try {
      unlisten = await bridge.onExportProgress((p) =>
        setExportProgress(`${p.stage}: ${p.message}`),
      );
      const outcome = await bridge.exportMp4(exportOutput, exportQuality);
      setExportProgress("");
      setStatus(
        outcome.validation_failures.length === 0
          ? `Exported ${outcome.output} (${outcome.probe.duration_seconds.toFixed(2)}s, adapter ${outcome.adapter.name}).`
          : `Exported with validation failures: ${outcome.validation_failures.join("; ")}`,
      );
    } catch (e) {
      fail(e);
    } finally {
      unlisten?.();
    }
  };

  const inspectAsset = async (asset: string) => {
    if (!tauri) {
      setInspect(demoFoxInspect);
      setStatus("Demo inspect: bundled Fox manifest (real Phase 2 CI data).");
      return;
    }
    try {
      const path = projectDir ? `${projectDir}/${asset}` : asset;
      setInspect(await bridge.inspectAsset(path));
      setStatus(`Inspected ${asset}.`);
    } catch (e) {
      fail(e);
    }
  };

  const splitAtPlayhead = () => {
    if (!selection) return;
    if (selection.kind === "action")
      void apply({ type: "splitAction", index: selection.index, at_frame: playhead });
    else if (selection.kind === "audio")
      void apply({ type: "splitAudio", index: selection.index, at_frame: playhead });
    else if (selection.kind === "layer")
      void apply({ type: "splitLayer", index: selection.index, at_frame: playhead });
    else setStatus("Split works for action/audio/layer clips; dialogue split is planned.");
  };
  const duplicateSelection = () => {
    if (!selection || !("index" in selection)) return;
    const map = {
      action: "duplicateAction",
      audio: "duplicateAudio",
      dialogue: "duplicateDialogue",
      cue: "duplicateCue",
      layer: "duplicateLayer",
    } as const;
    const type = map[selection.kind as keyof typeof map];
    if (type) void apply({ type, index: selection.index } as Edit);
  };
  const deleteSelection = () => {
    if (!selection || !("index" in selection)) return;
    const map = {
      action: "deleteAction",
      audio: "deleteAudio",
      dialogue: "deleteDialogue",
      cue: "deleteCue",
      layer: "deleteLayer",
    } as const;
    const type = map[selection.kind as keyof typeof map];
    if (type) {
      void apply({ type, index: selection.index } as Edit);
      setSelection(null);
    }
  };

  const startPanelDrag = (
    e: ReactPointerEvent,
    applyDrag: (dx: number, dy: number) => void,
  ) => {
    e.preventDefault();
    const startX = e.clientX;
    const startY = e.clientY;
    const move = (ev: PointerEvent) => applyDrag(ev.clientX - startX, ev.clientY - startY);
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  return (
    <div className="app">
      <header className="toolbar">
        <div className="brand">
          RustMotion <span>Studio</span>
        </div>
        <div className="project-title">
          {project.name}
          {dirty ? " •" : ""}
          <span className="muted">
            {" "}
            {project.width}×{project.height} · {project.fps}fps · {project.duration_frames}f
          </span>
        </div>
        <input
          className="path-input"
          value={pathInput}
          onChange={(e) => setPathInput(e.target.value)}
          aria-label="Project path"
        />
        <button onClick={() => void openProject()}>Open</button>
        <button onClick={() => void newProject()}>New</button>
        <button onClick={() => void save()}>Save</button>
        <button onClick={() => void undo()} disabled={!canUndo}>
          Undo
        </button>
        <button onClick={() => void redo()} disabled={!canRedo}>
          Redo
        </button>
        <button onClick={() => void validate()}>Validate</button>
        <button
          onClick={() => {
            if (tauri) void requestPreview(playhead);
            else setStatus("Demo preview is schematic; Tauri renders the real frame here.");
          }}
        >
          Preview frame
        </button>
        <span className={tauri ? "badge live" : "badge demo"}>{tauri ? "TAURI" : "DEMO MODE"}</span>
      </header>

      <div
        className="workspace"
        style={{ gridTemplateColumns: `${leftWidth}px 5px 1fr 5px ${rightWidth}px` }}
      >
        <aside className="sidebar">
          <Hierarchy
            project={project}
            selection={selection}
            onSelect={setSelection}
            onInspect={(asset) => void inspectAsset(asset)}
          />
          {inspect && (
            <section className="panel">
              <h3>Asset inspect</h3>
              <p className="muted">
                {inspect.joints.length} joints · {inspect.vertices} verts · {inspect.triangles}{" "}
                tris
              </p>
              <ul className="plain">
                {inspect.clips.map((c) => (
                  <li key={c.name}>
                    {c.name} <span className="muted">{c.duration_seconds.toFixed(3)}s</span>
                  </li>
                ))}
              </ul>
            </section>
          )}
          <section className="panel planned">
            <h3>Planned</h3>
            <ul className="plain muted">
              <li>Live 3D viewport</li>
              <li>Physics / particles</li>
              <li>Multi-scene sequencing</li>
              <li>Camera preset drag</li>
            </ul>
          </section>
        </aside>
        <div
          className="divider vertical"
          onPointerDown={(e) => {
            const start = leftWidth;
            startPanelDrag(e, (dx) => setLeftWidth(Math.max(160, Math.min(420, start + dx))));
          }}
        />
        <main className="center">
          <Viewport
            project={project}
            playhead={playhead}
            playing={playing}
            previewImg={previewImg}
            adapterName={adapterName}
            tauri={tauri}
            onTogglePlay={() => setPlaying((p) => !p)}
            onStep={(delta) =>
              setPlayhead((f) =>
                Math.max(0, Math.min(project.duration_frames - 1, f + delta)),
              )
            }
          />
          <section className="exportbar">
            <label>
              Export MP4
              <input value={exportOutput} onChange={(e) => setExportOutput(e.target.value)} />
            </label>
            <select value={exportQuality} onChange={(e) => setExportQuality(e.target.value)}>
              <option value="draft">draft</option>
              <option value="standard">standard</option>
              <option value="high">high</option>
            </select>
            <button onClick={() => void exportMp4()}>{tauri ? "Export" : "Export (Tauri only)"}</button>
            {exportProgress && <span className="muted">{exportProgress}</span>}
          </section>
        </main>
        <div
          className="divider vertical"
          onPointerDown={(e) => {
            const start = rightWidth;
            startPanelDrag(e, (dx) => setRightWidth(Math.max(220, Math.min(520, start - dx))));
          }}
        />
        <aside className="inspector">
          <Inspector project={project} selection={selection} apply={apply} validation={validation} />
        </aside>
      </div>

      <div
        className="divider horizontal"
        onPointerDown={(e) => {
          const start = timelineHeight;
          startPanelDrag(e, (_dx, dy) =>
            setTimelineHeight(Math.max(150, Math.min(520, start - dy))),
          );
        }}
      />
      <section className="timeline" style={{ height: timelineHeight }}>
        <Timeline
          project={project}
          clips={clips}
          tracks={tracks}
          playhead={playhead}
          setPlayhead={setPlayhead}
          zoom={zoom}
          setZoom={setZoom}
          snap={snap}
          setSnap={setSnap}
          locked={locked}
          setLocked={setLocked}
          hidden={hidden}
          setHidden={setHidden}
          selection={selection}
          onSelect={setSelection}
          apply={apply}
          onSplit={splitAtPlayhead}
          onDuplicate={duplicateSelection}
          onDelete={deleteSelection}
        />
      </section>
      <footer className="statusbar">
        <span>{status}</span>
        <span className="muted">
          frame {playhead} · {frameToTimecode(playhead, project.fps)}
          {validation ? (validation.valid ? " · valid" : " · INVALID") : ""}
        </span>
      </footer>
    </div>
  );
}

function Hierarchy(props: {
  project: Project;
  selection: Selection;
  onSelect: (s: Selection) => void;
  onInspect: (asset: string) => void;
}) {
  const { project, selection, onSelect } = props;
  const item = (label: string, sel: Selection, sub?: string) => (
    <li key={label + JSON.stringify(sel)}>
      <button
        className={sameSelection(selection, sel) ? "tree selected" : "tree"}
        onClick={() => onSelect(sel)}
      >
        {label}
        {sub && <span className="muted"> {sub}</span>}
      </button>
    </li>
  );
  const assets = [
    ...project.characters.map((c) => c.asset),
    ...project.audio_clips.map((c) => c.file),
    ...project.dialogue.flatMap((d) => (d.audio ? [d.audio] : [])),
    ...project.layers.flatMap((l) => ("Image" in l.kind ? [l.kind.Image.asset] : [])),
  ];
  return (
    <>
      <section className="panel">
        <h3>Scene hierarchy</h3>
        <h4>Objects</h4>
        <ul className="plain">
          {project.objects.map((o) => item(o.id, { kind: "object", id: o.id }, o.kind))}
        </ul>
        <h4>Characters</h4>
        <ul className="plain">
          {project.characters.map((c) => item(c.id, { kind: "character", id: c.id }, c.asset))}
        </ul>
        <h4>Layers</h4>
        <ul className="plain">
          {project.layers.map((l, index) => item(l.id, { kind: "layer", index }))}
        </ul>
        <ul className="plain">
          {item("Camera", { kind: "camera" }, project.camera_track ? "track" : "static")}
          {item("Subtitle style", { kind: "subtitleStyle" })}
          {item("Project settings", { kind: "project" })}
        </ul>
      </section>
      <section className="panel">
        <h3>Assets</h3>
        <ul className="plain">
          {assets.map((asset) => (
            <li key={asset}>
              <button
                className="tree"
                title={asset.endsWith(".glb") ? "Inspect GLB" : asset}
                onClick={() => {
                  if (asset.endsWith(".glb")) props.onInspect(asset);
                }}
              >
                {asset}
                {asset.endsWith(".glb") && <span className="muted"> inspect</span>}
              </button>
            </li>
          ))}
        </ul>
      </section>
    </>
  );
}

function Viewport(props: {
  project: Project;
  playhead: number;
  playing: boolean;
  previewImg: string | null;
  adapterName: string;
  tauri: boolean;
  onTogglePlay: () => void;
  onStep: (delta: number) => void;
}) {
  const { project, playhead } = props;
  const activeDialogue = project.dialogue.find(
    (d) => playhead >= d.start_frame && playhead < d.start_frame + d.duration_frames,
  );
  const activeAction = [...project.actions]
    .reverse()
    .find((a) => playhead >= a.start_frame && playhead < a.start_frame + a.duration_frames);
  const titleLayer = project.layers.find(
    (l) => "Text" in l.kind && playhead >= l.start_frame && playhead < l.start_frame + l.duration_frames,
  );
  const lowerThird = project.layers.find(
    (l) =>
      "LowerThird" in l.kind && playhead >= l.start_frame && playhead < l.start_frame + l.duration_frames,
  );
  const orbit = project.camera_track?.motion.Orbit as
    | { angle_start_deg: number; angle_end_deg: number }
    | undefined;
  const angle = orbit
    ? orbit.angle_start_deg +
      ((orbit.angle_end_deg - orbit.angle_start_deg) * playhead) /
        Math.max(1, project.duration_frames)
    : 0;
  const karaokeWord = activeDialogue?.words.find(
    (w) => playhead >= w.start_frame && playhead < w.end_frame,
  );

  return (
    <section className="viewport-wrap">
      <div className="viewport">
        {props.previewImg ? (
          <img src={props.previewImg} alt={`Rendered frame ${playhead}`} />
        ) : (
          <div className="schematic" aria-label="Schematic demo preview">
            <div className="sky" />
            <div className="ground" />
            <div className="fox" style={{ transform: `translateX(${Math.sin(playhead / 9) * 14}px)` }}>
              <div className="fox-body" />
              <div className="fox-head" />
              <div className="fox-tail" />
              <div className="fox-legs" />
            </div>
            {titleLayer && "Text" in titleLayer.kind && (
              <div className="vp-title">{titleLayer.kind.Text.text}</div>
            )}
            {lowerThird && "LowerThird" in lowerThird.kind && (
              <div className="vp-lower">
                <strong>{lowerThird.kind.LowerThird.title}</strong>
                <span>{lowerThird.kind.LowerThird.subtitle}</span>
              </div>
            )}
            {activeDialogue && (
              <div className="vp-subtitle">
                {activeDialogue.words.length > 0
                  ? activeDialogue.words.map((w) => (
                      <span key={w.start_frame} className={karaokeWord === w ? "karaoke" : ""}>
                        {w.text}{" "}
                      </span>
                    ))
                  : activeDialogue.text}
              </div>
            )}
            <div className="vp-badge">
              {props.tauri ? "Press Preview frame for a real render" : "Demo schematic preview"}
              {activeAction ? ` · ${activeAction.clip}` : ""}
              {orbit ? ` · orbit ${angle.toFixed(0)}°` : ""}
            </div>
          </div>
        )}
        <div className="vp-frame">
          frame {playhead} / {project.duration_frames - 1} ·{" "}
          {frameToTimecode(playhead, project.fps)}
          {props.adapterName ? ` · ${props.adapterName}` : ""}
        </div>
      </div>
      <div className="transport">
        <button onClick={() => props.onStep(-10)}>|◀◀</button>
        <button onClick={() => props.onStep(-1)}>◀</button>
        <button className="play" onClick={props.onTogglePlay}>
          {props.playing ? "Pause" : "Play"}
        </button>
        <button onClick={() => props.onStep(1)}>▶</button>
        <button onClick={() => props.onStep(10)}>▶▶|</button>
        <span className="muted">space play/pause · ←/→ step · ctrl+z/y/s</span>
      </div>
    </section>
  );
}

function TransformFields(props: {
  transform: Transform;
  onCommit: (t: Transform) => void;
}) {
  const t = props.transform;
  const set = (group: "position" | "rotation_euler_deg" | "scale", axis: "x" | "y" | "z", v: number) =>
    props.onCommit({ ...t, [group]: { ...t[group], [axis]: v } });
  return (
    <>
      {(["position", "rotation_euler_deg", "scale"] as const).map((group) => (
        <div className="field-row" key={group}>
          <span className="field-group">
            {group === "rotation_euler_deg" ? "rotation°" : group}
          </span>
          {(["x", "y", "z"] as const).map((axis) => (
            <NumField
              key={axis}
              label={axis}
              value={t[group][axis]}
              step={0.1}
              onCommit={(v) => set(group, axis, v)}
            />
          ))}
        </div>
      ))}
    </>
  );
}

function Inspector(props: {
  project: Project;
  selection: Selection;
  apply: (edit: Edit) => Promise<void>;
  validation: ValidationReport | null;
}) {
  const { project, selection, apply } = props;
  let body: ReactNode = <p className="muted">Select a clip or scene item.</p>;
  let title = "Inspector";

  if (selection?.kind === "action" && project.actions[selection.index]) {
    const a = project.actions[selection.index];
    const index = selection.index;
    title = `Action · ${a.clip}`;
    body = (
      <>
        <TextField label="clip" value={a.clip} onCommit={(clip) => void apply({ type: "setAction", index, clip, speed: a.speed, blend_in_frames: a.blend_in_frames, loop_mode: a.loop_mode })} />
        <NumField label="start frame" value={a.start_frame} onCommit={(v) => void apply({ type: "trimAction", index, start_frame: Math.max(0, Math.round(v)), duration_frames: a.duration_frames })} />
        <NumField label="duration" value={a.duration_frames} onCommit={(v) => void apply({ type: "trimAction", index, start_frame: a.start_frame, duration_frames: Math.max(1, Math.round(v)) })} />
        <NumField label="blend in" value={a.blend_in_frames} onCommit={(v) => void apply({ type: "setAction", index, clip: a.clip, speed: a.speed, blend_in_frames: Math.max(0, Math.round(v)), loop_mode: a.loop_mode })} />
        <NumField label="speed" value={a.speed} step={0.1} onCommit={(v) => void apply({ type: "setAction", index, clip: a.clip, speed: v, blend_in_frames: a.blend_in_frames, loop_mode: a.loop_mode })} />
        <label className="field">
          <span>loop</span>
          <select
            value={a.loop_mode}
            onChange={(e) => void apply({ type: "setAction", index, clip: a.clip, speed: a.speed, blend_in_frames: a.blend_in_frames, loop_mode: e.target.value })}
          >
            <option>Once</option>
            <option>Loop</option>
            <option>PingPong</option>
          </select>
        </label>
        <p className="muted">character: {a.character}</p>
      </>
    );
  } else if (selection?.kind === "dialogue" && project.dialogue[selection.index]) {
    const d = project.dialogue[selection.index];
    const index = selection.index;
    title = "Dialogue / subtitle cue";
    body = (
      <>
        <TextField label="text" value={d.text} multiline onCommit={(text) => void apply({ type: "editDialogue", index, text, language: d.language, emotion: d.emotion })} />
        <NumField label="start frame" value={d.start_frame} onCommit={(v) => void apply({ type: "moveDialogue", index, start_frame: Math.max(0, Math.round(v)) })} />
        <NumField label="duration" value={d.duration_frames} onCommit={(v) => void apply({ type: "trimDialogue", index, start_frame: d.start_frame, duration_frames: Math.max(1, Math.round(v)) })} />
        <TextField label="language" value={d.language} onCommit={(language) => void apply({ type: "editDialogue", index, text: d.text, language, emotion: d.emotion })} />
        <TextField label="emotion" value={d.emotion ?? ""} onCommit={(emotion) => void apply({ type: "editDialogue", index, text: d.text, language: d.language, emotion: emotion || null })} />
        <p className="muted">
          {d.character ?? "no character"} · {d.audio ?? "no audio"} · {d.words.length} karaoke words
        </p>
      </>
    );
  } else if (selection?.kind === "cue" && project.subtitle_cues[selection.index]) {
    const c = project.subtitle_cues[selection.index];
    const index = selection.index;
    title = "Subtitle cue";
    body = (
      <>
        <TextField label="text" value={c.text} multiline onCommit={(text) => void apply({ type: "editCueText", index, text })} />
        <NumField label="start frame" value={c.start_frame} onCommit={(v) => void apply({ type: "moveCue", index, start_frame: Math.max(0, Math.round(v)) })} />
        <NumField label="end frame" value={c.end_frame} onCommit={(v) => void apply({ type: "trimCue", index, start_frame: c.start_frame, end_frame: Math.round(v) })} />
      </>
    );
  } else if (selection?.kind === "audio" && project.audio_clips[selection.index]) {
    const c = project.audio_clips[selection.index];
    const index = selection.index;
    title = `Audio · ${c.id}`;
    body = (
      <>
        <NumField label="start frame" value={c.start_frame} onCommit={(v) => void apply({ type: "moveAudio", index, start_frame: Math.max(0, Math.round(v)) })} />
        <NumField label="duration" value={c.duration_frames ?? 0} onCommit={(v) => void apply({ type: "trimAudio", index, start_frame: c.start_frame, duration_frames: Math.max(1, Math.round(v)) })} />
        <NumField label="gain dB" value={c.gain_db} step={0.5} onCommit={(v) => void apply({ type: "setAudio", index, gain_db: v, fade_in_frames: c.fade_in_frames, fade_out_frames: c.fade_out_frames })} />
        <NumField label="fade in" value={c.fade_in_frames} onCommit={(v) => void apply({ type: "setAudio", index, gain_db: c.gain_db, fade_in_frames: Math.max(0, Math.round(v)), fade_out_frames: c.fade_out_frames })} />
        <NumField label="fade out" value={c.fade_out_frames} onCommit={(v) => void apply({ type: "setAudio", index, gain_db: c.gain_db, fade_in_frames: c.fade_in_frames, fade_out_frames: Math.max(0, Math.round(v)) })} />
        <p className="muted">{c.file}</p>
      </>
    );
  } else if (selection?.kind === "layer" && project.layers[selection.index]) {
    const l = project.layers[selection.index];
    const index = selection.index;
    title = `Layer · ${l.id}`;
    body = (
      <>
        <NumField label="start frame" value={l.start_frame} onCommit={(v) => void apply({ type: "moveLayer", index, start_frame: Math.max(0, Math.round(v)) })} />
        <NumField label="duration" value={l.duration_frames} onCommit={(v) => void apply({ type: "trimLayer", index, start_frame: l.start_frame, duration_frames: Math.max(1, Math.round(v)) })} />
        <NumField label="opacity" value={l.opacity} step={0.05} onCommit={(v) => void apply({ type: "setLayer", index, opacity: Math.max(0, Math.min(1, v)), position_x: l.position.x, position_y: l.position.y })} />
        <NumField label="position x" value={l.position.x} step={0.01} onCommit={(v) => void apply({ type: "setLayer", index, opacity: l.opacity, position_x: v, position_y: l.position.y })} />
        <NumField label="position y" value={l.position.y} step={0.01} onCommit={(v) => void apply({ type: "setLayer", index, opacity: l.opacity, position_x: l.position.x, position_y: v })} />
        <p className="muted">{layerLabel(project, index)}</p>
      </>
    );
  } else if (selection?.kind === "object") {
    const object = project.objects.find((o) => o.id === selection.id);
    if (object) {
      title = `Object · ${object.id}`;
      const c = object.material.base_color;
      const swatch = `rgb(${Math.round(Math.sqrt(c.r) * 255)},${Math.round(Math.sqrt(c.g) * 255)},${Math.round(Math.sqrt(c.b) * 255)})`;
      body = (
        <>
          <TransformFields
            transform={object.transform}
            onCommit={(transform) => void apply({ type: "setObjectTransform", id: object.id, transform })}
          />
          <div className="field-row">
            <span className="field-group">color</span>
            <span className="swatch" style={{ background: swatch }} />
            {(["r", "g", "b"] as const).map((axis) => (
              <NumField
                key={axis}
                label={axis}
                value={c[axis]}
                step={0.05}
                onCommit={(v) =>
                  void apply({
                    type: "setObjectColor",
                    id: object.id,
                    color: { ...c, [axis]: Math.max(0, Math.min(1, v)) },
                  })
                }
              />
            ))}
          </div>
          <p className="muted">{object.kind} · linear color</p>
        </>
      );
    }
  } else if (selection?.kind === "character") {
    const character = project.characters.find((c) => c.id === selection.id);
    if (character) {
      title = `Character · ${character.id}`;
      body = (
        <>
          <TransformFields
            transform={character.transform}
            onCommit={(transform) =>
              void apply({
                type: "setCharacterTransform",
                id: character.id,
                transform,
                root_motion: character.root_motion,
              })
            }
          />
          <label className="field">
            <span>root motion</span>
            <input
              type="checkbox"
              checked={character.root_motion}
              onChange={(e) =>
                void apply({
                  type: "setCharacterTransform",
                  id: character.id,
                  transform: character.transform,
                  root_motion: e.target.checked,
                })
              }
            />
          </label>
          <p className="muted">{character.asset}</p>
        </>
      );
    }
  } else if (selection?.kind === "camera") {
    const camera = project.camera;
    title = "Camera";
    const setVec = (group: "position" | "look_at", axis: "x" | "y" | "z", v: number) =>
      void apply({ type: "setCamera", camera: { ...camera, [group]: { ...camera[group], [axis]: v } } });
    body = (
      <>
        {(["position", "look_at"] as const).map((group) => (
          <div className="field-row" key={group}>
            <span className="field-group">{group}</span>
            {(["x", "y", "z"] as const).map((axis) => (
              <NumField key={axis} label={axis} value={camera[group][axis]} step={0.1} onCommit={(v) => setVec(group, axis, v)} />
            ))}
          </div>
        ))}
        <NumField label="fov°" value={camera.fov_degrees} onCommit={(v) => void apply({ type: "setCamera", camera: { ...camera, fov_degrees: v } })} />
        <p className="muted">
          {project.camera_track
            ? `track: ${Object.keys(project.camera_track.motion)[0]} (preset editing planned)`
            : "static camera"}
        </p>
      </>
    );
  } else if (selection?.kind === "subtitleStyle") {
    const style = project.subtitle_style;
    title = "Subtitle style";
    body = style ? (
      <>
        <NumField label="font size" value={style.font_size_px} onCommit={(v) => void apply({ type: "setSubtitleStyle", style: { ...style, font_size_px: v } })} />
        <NumField label="outline" value={style.outline_width_px} step={0.5} onCommit={(v) => void apply({ type: "setSubtitleStyle", style: { ...style, outline_width_px: v } })} />
        <NumField label="margin" value={style.margin_px} onCommit={(v) => void apply({ type: "setSubtitleStyle", style: { ...style, margin_px: v } })} />
        <label className="field">
          <span>bold</span>
          <input type="checkbox" checked={style.bold} onChange={(e) => void apply({ type: "setSubtitleStyle", style: { ...style, bold: e.target.checked } })} />
        </label>
        <label className="field">
          <span>position</span>
          <select value={style.position} onChange={(e) => void apply({ type: "setSubtitleStyle", style: { ...style, position: e.target.value as "Bottom" | "Top" } })}>
            <option>Bottom</option>
            <option>Top</option>
          </select>
        </label>
        <label className="field">
          <span>align</span>
          <select value={style.align} onChange={(e) => void apply({ type: "setSubtitleStyle", style: { ...style, align: e.target.value as "Left" | "Center" | "Right" } })}>
            <option>Left</option>
            <option>Center</option>
            <option>Right</option>
          </select>
        </label>
        <div className="field-row">
          <span className="field-group">text rgb</span>
          {(["r", "g", "b"] as const).map((axis) => (
            <NumField
              key={axis}
              label={axis}
              value={style.color[axis]}
              onCommit={(v) =>
                void apply({
                  type: "setSubtitleStyle",
                  style: { ...style, color: { ...style.color, [axis]: Math.max(0, Math.min(255, Math.round(v))) } },
                })
              }
            />
          ))}
        </div>
      </>
    ) : (
      <p className="muted">No subtitle style in this project (defaults apply).</p>
    );
  } else if (selection?.kind === "project") {
    title = "Project settings";
    const settings = (patch: Partial<Project>) =>
      void apply({
        type: "setProjectSettings",
        name: patch.name ?? project.name,
        width: patch.width ?? project.width,
        height: patch.height ?? project.height,
        fps: patch.fps ?? project.fps,
        duration_frames: patch.duration_frames ?? project.duration_frames,
      });
    body = (
      <>
        <TextField label="name" value={project.name} onCommit={(name) => settings({ name })} />
        <NumField label="width" value={project.width} onCommit={(v) => settings({ width: Math.round(v) })} />
        <NumField label="height" value={project.height} onCommit={(v) => settings({ height: Math.round(v) })} />
        <NumField label="fps" value={project.fps} onCommit={(v) => settings({ fps: Math.round(v) })} />
        <NumField label="duration frames" value={project.duration_frames} onCommit={(v) => settings({ duration_frames: Math.round(v) })} />
        <p className="muted">format v{project.format_version}</p>
        {props.validation && (
          <div>
            <p className={props.validation.valid ? "ok" : "error"}>
              {props.validation.valid ? "Valid (structure + assets)" : "Invalid"}
            </p>
            {props.validation.errors.map((e) => (
              <p className="error" key={e}>{e}</p>
            ))}
          </div>
        )}
      </>
    );
  }

  return (
    <section className="panel inspector-panel">
      <h3>{title}</h3>
      {body}
    </section>
  );
}

function Timeline(props: {
  project: Project;
  clips: TimelineClip[];
  tracks: TrackId[];
  playhead: number;
  setPlayhead: (f: number) => void;
  zoom: number;
  setZoom: (z: number) => void;
  snap: boolean;
  setSnap: (s: boolean) => void;
  locked: Set<TrackId>;
  setLocked: (s: Set<TrackId>) => void;
  hidden: Set<TrackId>;
  setHidden: (s: Set<TrackId>) => void;
  selection: Selection;
  onSelect: (s: Selection) => void;
  apply: (edit: Edit) => Promise<void>;
  onSplit: () => void;
  onDuplicate: () => void;
  onDelete: () => void;
}) {
  const { project, zoom } = props;
  const [drag, setDrag] = useState<{ clip: TimelineClip; span: ClipSpan } | null>(null);
  const laneWidth = Math.max(600, frameToPx(project.duration_frames, zoom) + 80);
  const step = rulerStep(zoom, project.fps);
  const ticks: number[] = [];
  for (let f = 0; f <= project.duration_frames; f += step) ticks.push(f);

  const snapCandidates = (exclude?: TimelineClip) => [
    props.playhead,
    ...gridCandidates(project.duration_frames, project.fps),
    ...props.clips
      .filter((c) => c !== exclude)
      .flatMap((c) => [c.start, c.start + c.duration]),
  ];

  const commitSpan = (clip: TimelineClip, span: ClipSpan, mode: "move" | "trim") => {
    const index = clip.index;
    if (clip.track === "actions")
      void props.apply(
        mode === "move"
          ? { type: "moveAction", index, start_frame: span.start }
          : { type: "trimAction", index, start_frame: span.start, duration_frames: span.duration },
      );
    else if (clip.track === "audio")
      void props.apply(
        mode === "move"
          ? { type: "moveAudio", index, start_frame: span.start }
          : { type: "trimAudio", index, start_frame: span.start, duration_frames: span.duration },
      );
    else if (clip.track === "dialogue")
      void props.apply(
        mode === "move"
          ? { type: "moveDialogue", index, start_frame: span.start }
          : { type: "trimDialogue", index, start_frame: span.start, duration_frames: span.duration },
      );
    else if (clip.track === "cues")
      void props.apply(
        mode === "move"
          ? { type: "moveCue", index, start_frame: span.start }
          : { type: "trimCue", index, start_frame: span.start, end_frame: span.start + span.duration },
      );
    else if (clip.track === "layers")
      void props.apply(
        mode === "move"
          ? { type: "moveLayer", index, start_frame: span.start }
          : { type: "trimLayer", index, start_frame: span.start, duration_frames: span.duration },
      );
  };

  const startClipDrag = (e: ReactPointerEvent, clip: TimelineClip) => {
    props.onSelect(clip.selection);
    if (!clip.draggable || props.locked.has(clip.track)) return;
    e.preventDefault();
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const offsetX = e.clientX - rect.left;
    const mode: "move" | "left" | "right" =
      offsetX < 8 ? "left" : offsetX > rect.width - 8 ? "right" : "move";
    const startX = e.clientX;
    const orig: ClipSpan = { start: clip.start, duration: clip.duration };
    let current = orig;
    const move = (ev: PointerEvent) => {
      const delta = pxToFrame(ev.clientX - startX, zoom);
      if (mode === "move") {
        const snapped = snapFrame(orig.start + delta, snapCandidates(clip), 4, props.snap);
        current = clampMove(orig, snapped, project.duration_frames);
      } else {
        const edgeFrame =
          mode === "left" ? orig.start + delta : orig.start + orig.duration + delta;
        const snapped = snapFrame(edgeFrame, snapCandidates(clip), 4, props.snap);
        current = clampTrim(orig, mode, snapped, project.duration_frames);
      }
      setDrag({ clip, span: current });
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      setDrag(null);
      if (current.start !== orig.start || current.duration !== orig.duration) {
        commitSpan(clip, current, mode === "move" ? "move" : "trim");
      }
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  const scrub = (e: ReactPointerEvent) => {
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const toFrame = (clientX: number) =>
      Math.max(0, Math.min(project.duration_frames - 1, pxToFrame(clientX - rect.left, zoom)));
    props.setPlayhead(toFrame(e.clientX));
    const move = (ev: PointerEvent) => props.setPlayhead(toFrame(ev.clientX));
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  const toggleSet = (
    set: Set<TrackId>,
    setSet: (s: Set<TrackId>) => void,
    track: TrackId,
  ) => {
    const next = new Set(set);
    if (next.has(track)) next.delete(track);
    else next.add(track);
    setSet(next);
  };

  return (
    <>
      <div className="timeline-toolbar">
        <strong>Timeline</strong>
        <button onClick={props.onSplit} title="Split selected clip at playhead">
          Split
        </button>
        <button onClick={props.onDuplicate}>Duplicate</button>
        <button onClick={props.onDelete}>Delete</button>
        <label>
          <input
            type="checkbox"
            checked={props.snap}
            onChange={(e) => props.setSnap(e.target.checked)}
          />{" "}
          Snap
        </label>
        <label>
          Zoom
          <input
            type="range"
            min={0.4}
            max={8}
            step={0.1}
            value={zoom}
            onChange={(e) => props.setZoom(Number(e.target.value))}
          />
        </label>
        <span className="muted">
          drag clip to move · drag edges to trim · click ruler to scrub
        </span>
      </div>
      <div className="timeline-body">
        <div className="track-labels">
          <div className="ruler-label">frame / time</div>
          {props.tracks.map((track) => (
            <div
              className="track-label"
              key={track}
              style={{ height: props.hidden.has(track) ? 22 : 38 }}
            >
              <span>{TRACK_LABELS[track]}</span>
              <button
                className={props.locked.has(track) ? "mini active" : "mini"}
                title="Lock track"
                onClick={() => toggleSet(props.locked, props.setLocked, track)}
              >
                lock
              </button>
              <button
                className={props.hidden.has(track) ? "mini active" : "mini"}
                title="Hide track"
                onClick={() => toggleSet(props.hidden, props.setHidden, track)}
              >
                hide
              </button>
            </div>
          ))}
        </div>
        <div className="timeline-scroll">
          <div className="timeline-lanes" style={{ width: laneWidth }}>
            <div className="ruler" onPointerDown={scrub}>
              {ticks.map((f) => (
                <span key={f} className="tick" style={{ left: frameToPx(f, zoom) }}>
                  {f} · {frameToTimecode(f, project.fps)}
                </span>
              ))}
            </div>
            {props.tracks.map((track) => (
              <div
                className={`lane lane-${track}`}
                key={track}
                style={{ height: props.hidden.has(track) ? 22 : 38 }}
              >
                {!props.hidden.has(track) &&
                  props.clips
                    .filter((c) => c.track === track)
                    .map((clip) => {
                      const span =
                        drag && drag.clip === clip
                          ? drag.span
                          : { start: clip.start, duration: clip.duration };
                      const selected = sameSelection(props.selection, clip.selection);
                      return (
                        <div
                          key={`${clip.track}-${clip.index}-${clip.label}`}
                          className={`clip clip-${track}${selected ? " selected" : ""}${clip.draggable ? "" : " static"}`}
                          style={{
                            left: frameToPx(span.start, zoom),
                            width: Math.max(10, frameToPx(span.duration, zoom)),
                          }}
                          title={`${clip.label} · ${span.start}..${span.start + span.duration}`}
                          onPointerDown={(e) => startClipDrag(e, clip)}
                        >
                          <span className="clip-label">{clip.label}</span>
                          {clip.sub && <span className="clip-sub">{clip.sub}</span>}
                        </div>
                      );
                    })}
              </div>
            ))}
            <div className="playhead" style={{ left: frameToPx(props.playhead, zoom) }} />
          </div>
        </div>
      </div>
    </>
  );
}
