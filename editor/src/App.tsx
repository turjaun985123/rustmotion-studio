import { useCallback, useEffect, useMemo, useRef, useState, type PointerEvent as ReactPointerEvent, type ReactNode } from "react";
import { bridge, isTauri } from "./bridge";
import { demoFoxInspect, demoProject } from "./demoProject";
import { applyEditDemo, History } from "./edits";
import {
  hasScenes,
  projectForScene,
  sceneAtFrame,
  sceneCount,
  sceneStarts,
  totalDuration,
  transitionAfter,
  transitionSpans,
  type TransitionSpan,
} from "./scenes";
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
import {
  defaultFog,
  normalizeLook,
  normalizeMaterial,
  type Color,
  type Edit,
  type FullMaterial,
  type InspectReport,
  type LookSettings,
  type MaterialAlphaMode,
  type Project,
  type RenderProfile,
  type Selection,
  type SessionState,
  type ToneMapping,
  type Transform,
  type ValidationReport,
} from "./types";

type TrackId = "actions" | "camera" | "audio" | "dialogue" | "cues" | "layers" | "transitions";

interface TimelineClip {
  track: TrackId;
  index: number;
  uid?: string;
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

/**
 * Clips for one scene's entities, positioned at global frames
 * (`offset` = the scene's global start) so they line up under
 * the scene bands. Entity times stay scene-local in the model.
 */
function buildClips(project: Project, offset = 0): TimelineClip[] {
  const clips: TimelineClip[] = [];
  project.actions.forEach((a, index) =>
    clips.push({
      track: "actions",
      index,
      uid: a.uid,
      start: offset + a.start_frame,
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
      uid: project.camera_track.uid,
      start: offset + project.camera_track.start_frame,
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
      uid: c.uid,
      start: offset + c.start_frame,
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
      uid: d.uid,
      start: offset + d.start_frame,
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
      uid: c.uid,
      start: offset + c.start_frame,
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
      uid: l.uid,
      start: offset + l.start_frame,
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
      uid: t.uid,
      start: offset + t.start_frame,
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

/** Range slider that previews locally and commits on release. */
function SliderField(props: {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  onCommit: (value: number) => void;
}) {
  const [value, setValue] = useState(props.value);
  useEffect(() => setValue(props.value), [props.value]);
  const commit = () => {
    if (value !== props.value) props.onCommit(value);
  };
  return (
    <label className="field slider-field">
      <span>{props.label}</span>
      <input
        type="range"
        min={props.min}
        max={props.max}
        step={props.step}
        value={value}
        onChange={(e) => setValue(Number(e.target.value))}
        onPointerUp={commit}
        onBlur={commit}
        onKeyUp={(e) => {
          if (e.key.startsWith("Arrow")) commit();
        }}
      />
      <output>{value.toFixed(2)}</output>
    </label>
  );
}

function ToggleField(props: {
  label: string;
  value: boolean;
  onCommit: (value: boolean) => void;
}) {
  return (
    <label className="field">
      <span>{props.label}</span>
      <input
        type="checkbox"
        checked={props.value}
        onChange={(e) => props.onCommit(e.target.checked)}
      />
    </label>
  );
}

/** Linear Color <-> sRGB hex picker (sqrt/square approximation,
 * matching the object color swatch). Alpha is preserved. */
function ColorField(props: {
  label: string;
  value: Color;
  onCommit: (color: Color) => void;
}) {
  const c = props.value;
  const hex = (v: number) =>
    Math.round(Math.sqrt(Math.max(0, Math.min(1, v))) * 255)
      .toString(16)
      .padStart(2, "0");
  return (
    <label className="field">
      <span>{props.label}</span>
      <input
        type="color"
        value={`#${hex(c.r)}${hex(c.g)}${hex(c.b)}`}
        onChange={(e) => {
          const n = parseInt(e.target.value.slice(1), 16);
          const lin = (byte: number) => (byte / 255) ** 2;
          props.onCommit({
            r: lin((n >> 16) & 255),
            g: lin((n >> 8) & 255),
            b: lin(n & 255),
            a: c.a,
          });
        }}
      />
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
  const [selectedScene, setSelectedScene] = useState(0);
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

  // Multi-scene (v4): playhead is a global frame; hierarchy,
  // inspector and timeline tracks show the selected scene's
  // entities, the viewport shows the playhead's scene. For v3
  // there is one implicit scene and everything is as before.
  const totalFrames = totalDuration(project);
  const starts = useMemo(() => sceneStarts(project), [project]);
  const count = sceneCount(project);
  const sceneIndex = Math.max(0, Math.min(selectedScene, count - 1));
  const viewProject = useMemo(
    () => projectForScene(project, sceneIndex),
    [project, sceneIndex],
  );
  const atPlayhead = sceneAtFrame(project, playhead);
  const playheadProject = useMemo(
    () => projectForScene(project, atPlayhead.sceneIndex),
    [project, atPlayhead.sceneIndex],
  );
  const sceneRows = useMemo(
    () =>
      hasScenes(project)
        ? (project.scenes ?? []).map((scene, index) => ({
            name: scene.name,
            duration: scene.duration_frames,
            start: starts[index] ?? 0,
          }))
        : [{ name: "Scene 1", duration: totalFrames, start: 0 }],
    [project, starts, totalFrames],
  );
  const clips = useMemo(
    () => buildClips(viewProject, starts[sceneIndex] ?? 0),
    [viewProject, starts, sceneIndex],
  );
  const tracks = useMemo(() => {
    const order: TrackId[] = ["actions", "camera", "audio", "dialogue", "cues", "layers", "transitions"];
    return order.filter((t) => t !== "cues" || viewProject.subtitle_cues.length > 0);
  }, [viewProject]);

  // Keep scene selection and playhead inside the sequence after
  // edits that shrink it (delete scene, undo, open project...).
  useEffect(() => {
    if (selectedScene > count - 1) setSelectedScene(count - 1);
    setPlayhead((f) => Math.max(0, Math.min(f, Math.max(0, totalFrames - 1))));
  }, [count, totalFrames, selectedScene]);

  const adoptState = useCallback((state: SessionState) => {
    setProject(state.project);
    setDirty(state.dirty);
    setCanUndo(state.can_undo);
    setCanRedo(state.can_redo);
    setValidation(state.validation);
    setProjectDir(state.project_dir);
    setPlayhead((f) => Math.min(f, Math.max(0, totalDuration(state.project) - 1)));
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
          setPlayhead((f) =>
            Math.max(0, Math.min(f, Math.max(0, totalDuration(next) - 1))),
          );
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
      setPlayhead((f) => (f + 1) % Math.max(1, totalFrames));
    }, 1000 / Math.max(1, project.fps));
    return () => clearInterval(timer);
  }, [playing, project.fps, totalFrames]);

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
        setPlayhead((f) => Math.min(totalFrames - 1, f + (e.shiftKey ? 10 : 1)));
      } else if (!typing && e.key === "ArrowLeft") {
        setPlayhead((f) => Math.max(0, f - (e.shiftKey ? 10 : 1)));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [undo, redo, save, totalFrames]);

  const openProject = async () => {
    if (!tauri) {
      setStatus("Demo mode: bundled fox-dialogue is already loaded; opening directories needs Tauri.");
      return;
    }
    try {
      adoptState(await bridge.openProject(pathInput));
      setSelectedScene(0);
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
      setSelectedScene(0);
      setPlayhead(50);
      setSelection({ kind: "dialogue", index: 0 });
      setDirty(false);
      setCanUndo(false);
      setCanRedo(false);
      setStatus("Demo reset to bundled fox-dialogue.");
      return;
    }
    try {
      const name = pathInput.split("/").filter(Boolean).pop() ?? "my-film";
      adoptState(await bridge.createProject(pathInput, name));
      setSelectedScene(0);
      setStatus(`Created ${pathInput}.`);
    } catch (e) {
      fail(e);
    }
  };

  const validate = async () => {
    if (!tauri) {
      setStatus(
        `Demo validation: ${count} scene(s), selected scene has ${viewProject.actions.length} actions, ${viewProject.dialogue.length} dialogue lines, ${viewProject.layers.length} layers (structural checks run in Rust).`,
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

  /**
   * Address an entity edit at the selected scene: wrap it in
   * byUid (stable entity ID, when the entity has one) or inScene
   * (scene-local addressing) so it lands in the right scene even
   * if indices shifted. Scene/project/subtitle-style edits pass
   * through untouched.
   */
  const applyInScene = useCallback(
    (edit: Edit) => {
      if (!hasScenes(project)) return apply(edit);
      const e = edit as { type: string; index?: number; id?: string };
      const passthrough = [
        "addScene", "removeScene", "reorderScene", "duplicateScene",
        "renameScene", "setSceneDuration", "setSequenceTransition",
        "inScene", "byUid", "setProjectSettings",
        "setSubtitleStyle",
      ];
      if (passthrough.includes(e.type)) return apply(edit);
      let uid: string | undefined;
      const lists: Record<string, { uid?: string }[]> = {
        Action: viewProject.actions,
        Audio: viewProject.audio_clips,
        Dialogue: viewProject.dialogue,
        Cue: viewProject.subtitle_cues,
        Layer: viewProject.layers,
      };
      for (const [suffix, list] of Object.entries(lists)) {
        if (e.type.endsWith(suffix) && e.index !== undefined) {
          uid = list[e.index]?.uid;
        }
      }
      if (e.type === "setObjectTransform" || e.type === "setObjectColor" || e.type === "setObjectMaterial") {
        uid = viewProject.objects.find((o) => o.id === e.id)?.uid;
      }
      if (e.type === "setCharacterTransform") {
        uid = viewProject.characters.find((c) => c.id === e.id)?.uid;
      }
      if (uid) return apply({ type: "byUid", uid, edit });
      return apply({ type: "inScene", scene: sceneIndex, edit });
    },
    [apply, project, viewProject, sceneIndex],
  );

  const splitAtPlayhead = () => {
    if (!selection) return;
    // Clip times are scene-local; the playhead is global.
    const localFrame = playhead - (starts[sceneIndex] ?? 0);
    if (selection.kind === "action")
      void applyInScene({ type: "splitAction", index: selection.index, at_frame: localFrame });
    else if (selection.kind === "audio")
      void applyInScene({ type: "splitAudio", index: selection.index, at_frame: localFrame });
    else if (selection.kind === "layer")
      void applyInScene({ type: "splitLayer", index: selection.index, at_frame: localFrame });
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
    if (type) void applyInScene({ type, index: selection.index } as Edit);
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
      void applyInScene({ type, index: selection.index } as Edit);
      setSelection(null);
    }
  };

  // Scene switcher actions. Selection/playhead updates are
  // optimistic (computed from the pre-edit layout); if Rust
  // rejects the edit the status bar shows why and the clamp
  // effect pulls selection/playhead back into range.
  const selectScene = (index: number) => {
    setSelectedScene(index);
    setPlayhead(starts[index] ?? 0);
    setSelection({ kind: "scene", index });
  };
  const addScene = () => {
    const duration = Math.max(1, project.fps) * 5;
    const newIndex = count;
    const newStart = totalDuration(project);
    const taken = new Set((project.scenes ?? []).map((scene) => scene.id));
    let id = `scene-${count + 1}`;
    for (let n = count + 2; taken.has(id); n += 1) id = `scene-${n}`;
    void apply({ type: "addScene", id, duration_frames: duration });
    setSelectedScene(newIndex);
    setPlayhead(newStart);
    setSelection({ kind: "scene", index: newIndex });
  };
  const duplicateSceneAt = (index: number) => {
    const row = sceneRows[index];
    const overlap = transitionAfter(project, index)?.duration_frames ?? 0;
    void apply({ type: "duplicateScene", index });
    setSelectedScene(index + 1);
    setPlayhead(row.start + row.duration - overlap);
    setSelection({ kind: "scene", index: index + 1 });
  };
  const deleteSceneAt = (index: number) => {
    if (count <= 1) {
      setStatus("Cannot delete the only scene.");
      return;
    }
    void apply({ type: "removeScene", index });
    const nextSelected =
      index < sceneIndex ? sceneIndex - 1 : Math.min(sceneIndex, count - 2);
    setSelectedScene(nextSelected);
    setSelection({ kind: "scene", index: nextSelected });
  };
  const moveScene = (index: number, direction: -1 | 1) => {
    const to = index + direction;
    if (to < 0 || to >= count) return;
    void apply({ type: "reorderScene", from: index, to });
    if (index === sceneIndex) setSelectedScene(to);
    else if (to === sceneIndex) setSelectedScene(index);
    setSelection({ kind: "scene", index: to });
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
            {project.width}×{project.height} · {project.fps}fps · {totalFrames}f · v
            {project.format_version} · {count} scene{count === 1 ? "" : "s"}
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
          <ScenePanel
            rows={sceneRows}
            selected={sceneIndex}
            isV4={hasScenes(project)}
            onSelect={selectScene}
            onAdd={addScene}
            onDuplicate={duplicateSceneAt}
            onDelete={deleteSceneAt}
            onMove={moveScene}
          />
          <Hierarchy
            project={viewProject}
            sceneName={sceneRows[sceneIndex]?.name ?? "Scene 1"}
            groups={project.scenes?.[sceneIndex]?.groups ?? []}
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
            project={playheadProject}
            playhead={atPlayhead.localFrame}
            globalFrame={playhead}
            totalFrames={totalFrames}
            sceneLabel={`Scene ${atPlayhead.sceneIndex + 1}/${count} · ${
              sceneRows[atPlayhead.sceneIndex]?.name ?? ""
            }${
              atPlayhead.transition
                ? ` → ${sceneRows[atPlayhead.transition.toIndex]?.name ?? ""} ${Math.round(
                    atPlayhead.transition.progress * 100,
                  )}%`
                : ""
            }`}
            playing={playing}
            previewImg={previewImg}
            adapterName={adapterName}
            tauri={tauri}
            onTogglePlay={() => setPlaying((p) => !p)}
            onStep={(delta) =>
              setPlayhead((f) => Math.max(0, Math.min(totalFrames - 1, f + delta)))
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
          <Inspector
            project={viewProject}
            selection={selection}
            apply={applyInScene}
            validation={validation}
            sceneIndex={sceneIndex}
            sceneCount={count}
            sceneName={sceneRows[sceneIndex]?.name ?? "Scene 1"}
            sceneDuration={viewProject.duration_frames}
            sceneStart={starts[sceneIndex] ?? 0}
            totalFrames={totalFrames}
            isV4={hasScenes(project)}
          />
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
          project={viewProject}
          totalFrames={totalFrames}
          clipOffset={starts[sceneIndex] ?? 0}
          clipLimit={viewProject.duration_frames}
          sceneBands={
            hasScenes(project)
              ? sceneRows.map((row, index) => ({ ...row, index }))
              : []
          }
          selectedScene={sceneIndex}
          onSelectScene={selectScene}
          transitions={transitionSpans(project)}
          playheadLocal={atPlayhead.localFrame}
          playheadScene={sceneRows[atPlayhead.sceneIndex]?.name ?? ""}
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
          apply={applyInScene}
          onSplit={splitAtPlayhead}
          onDuplicate={duplicateSelection}
          onDelete={deleteSelection}
        />
      </section>
      <footer className="statusbar">
        <span>{status}</span>
        <span className="muted">
          frame {playhead} · {frameToTimecode(playhead, project.fps)} · scene{" "}
          {atPlayhead.sceneIndex + 1}/{count} {sceneRows[atPlayhead.sceneIndex]?.name} ·
          local {atPlayhead.localFrame}
          {atPlayhead.transition
            ? ` · ${atPlayhead.transition.kind} ${Math.round(atPlayhead.transition.progress * 100)}%`
            : ""}
          {validation ? (validation.valid ? " · valid" : " · INVALID") : ""}
        </span>
      </footer>
    </div>
  );
}

function ScenePanel(props: {
  rows: { name: string; duration: number; start: number }[];
  selected: number;
  isV4: boolean;
  onSelect: (index: number) => void;
  onAdd: () => void;
  onDuplicate: (index: number) => void;
  onDelete: (index: number) => void;
  onMove: (index: number, direction: -1 | 1) => void;
}) {
  return (
    <section className="panel scene-panel">
      <h3>
        Scenes
        <button className="mini scene-add" onClick={props.onAdd} title="Add scene after selected">
          + Add
        </button>
      </h3>
      <ul className="plain">
        {props.rows.map((row, index) => (
          <li key={`${index}-${row.name}`} className="scene-row-wrap">
            <button
              className={index === props.selected ? "tree scene-row selected" : "tree scene-row"}
              onClick={() => props.onSelect(index)}
              title={`Select scene, move playhead to frame ${row.start}`}
            >
              {index + 1}. {row.name}
              <span className="muted">
                {" "}
                {row.duration}f @ {row.start}
              </span>
            </button>
            <span className="scene-actions">
              <button
                className="mini"
                title="Move scene up"
                disabled={index === 0}
                onClick={() => props.onMove(index, -1)}
              >
                ↑
              </button>
              <button
                className="mini"
                title="Move scene down"
                disabled={index === props.rows.length - 1}
                onClick={() => props.onMove(index, 1)}
              >
                ↓
              </button>
              <button className="mini" title="Duplicate scene" onClick={() => props.onDuplicate(index)}>
                dup
              </button>
              <button
                className="mini"
                title={props.rows.length <= 1 ? "Cannot delete the only scene" : "Delete scene"}
                disabled={props.rows.length <= 1}
                onClick={() => props.onDelete(index)}
              >
                del
              </button>
            </span>
          </li>
        ))}
      </ul>
      {!props.isV4 && (
        <p className="muted scene-note">v3 project — adding a scene upgrades it to v4.</p>
      )}
    </section>
  );
}

function Hierarchy(props: {
  project: Project;
  sceneName: string;
  groups: { uid: string; id: string; visible: boolean; locked: boolean }[];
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
    ...(project.assets ?? []).map((a) => a.path),
    ...project.characters.map((c) => c.asset),
    ...project.audio_clips.map((c) => c.file),
    ...project.dialogue.flatMap((d) => (d.audio ? [d.audio] : [])),
    ...project.layers.flatMap((l) => ("Image" in l.kind ? [l.kind.Image.asset] : [])),
  ].filter((asset, index, all) => all.indexOf(asset) === index);
  return (
    <>
      <section className="panel">
        <h3>Scene hierarchy</h3>
        <p className="muted hierarchy-scene">{props.sceneName}</p>
        <h4>Objects</h4>
        <ul className="plain">
          {project.objects.map((o) =>
            item(
              o.id,
              { kind: "object", id: o.id },
              `${o.kind}${o.visible === false ? " · hidden" : ""}${o.locked ? " · locked" : ""}`,
            ),
          )}
        </ul>
        <h4>Characters</h4>
        <ul className="plain">
          {project.characters.map((c) =>
            item(
              c.id,
              { kind: "character", id: c.id },
              `${c.asset}${c.visible === false ? " · hidden" : ""}${c.locked ? " · locked" : ""}`,
            ),
          )}
        </ul>
        {props.groups.length > 0 && (
          <>
            <h4>Groups</h4>
            <ul className="plain">
              {props.groups.map((g) => (
                <li key={g.uid} className="tree group-row">
                  {g.id}
                  <span className="muted">
                    {g.visible ? "" : " hidden"}
                    {g.locked ? " locked" : ""}
                  </span>
                </li>
              ))}
            </ul>
          </>
        )}
        <h4>Layers</h4>
        <ul className="plain">
          {project.layers.map((l, index) => item(l.id, { kind: "layer", index }))}
        </ul>
        <ul className="plain">
          {item("Camera", { kind: "camera" }, project.camera_track ? "track" : "static")}
          {item("Look / render", { kind: "look" }, normalizeLook(project.look).render_profile.toLowerCase())}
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
  /** Scene-local frame within `project` (the playhead's scene). */
  playhead: number;
  globalFrame: number;
  totalFrames: number;
  sceneLabel: string;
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
          <img src={props.previewImg} alt={`Rendered frame ${props.globalFrame}`} />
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
              {` · ${props.sceneLabel}`}
              {activeAction ? ` · ${activeAction.clip}` : ""}
              {orbit ? ` · orbit ${angle.toFixed(0)}°` : ""}
            </div>
          </div>
        )}
        <div className="vp-frame">
          frame {props.globalFrame} / {props.totalFrames - 1} · local {playhead} ·{" "}
          {frameToTimecode(props.globalFrame, project.fps)}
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
  sceneIndex: number;
  sceneCount: number;
  sceneName: string;
  sceneDuration: number;
  sceneStart: number;
  totalFrames: number;
  isV4: boolean;
}) {
  const { project, selection, apply } = props;
  let body: ReactNode = <p className="muted">Select a clip or scene item.</p>;
  let title = "Inspector";

  if (selection?.kind === "scene") {
    title = `Scene ${props.sceneIndex + 1}/${props.sceneCount}`;
    body = (
      <>
        <TextField
          label="name"
          value={props.sceneName}
          onCommit={(name) =>
            void apply({ type: "renameScene", index: props.sceneIndex, name })
          }
        />
        <NumField
          label="duration frames"
          value={props.sceneDuration}
          onCommit={(v) =>
            void apply({
              type: "setSceneDuration",
              index: props.sceneIndex,
              duration_frames: Math.max(1, Math.round(v)),
            })
          }
        />
        <p className="muted">
          global start frame {props.sceneStart} · sequence total {props.totalFrames}f ·{" "}
          {project.objects.length} objects · {project.characters.length} characters ·{" "}
          {project.dialogue.length} dialogue lines
        </p>
        <p className="muted">
          Add / duplicate / delete / reorder scenes in the Scenes panel. Hierarchy,
          inspector and timeline tracks show this scene.
        </p>
      </>
    );
  } else if (selection?.kind === "action" && project.actions[selection.index]) {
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
      const material = normalizeMaterial(object.material);
      const setMaterial = (patch: Partial<FullMaterial>) => {
        const m = { ...material, ...patch };
        void apply({
          type: "setObjectMaterial",
          id: object.id,
          metallic: m.metallic,
          roughness: m.roughness,
          emissive: m.emissive,
          alpha_mode: m.alpha_mode,
          alpha_cutoff: m.alpha_cutoff,
          double_sided: m.double_sided,
          cast_shadow: m.cast_shadow,
          receive_shadow: m.receive_shadow,
        });
      };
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
          <h4>Material (PBR)</h4>
          <SliderField label="metallic" value={material.metallic} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ metallic: v })} />
          <SliderField label="roughness" value={material.roughness} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ roughness: v })} />
          <ColorField label="emissive" value={material.emissive} onCommit={(emissive) => setMaterial({ emissive })} />
          <label className="field">
            <span>alpha mode</span>
            <select
              value={material.alpha_mode}
              onChange={(e) => setMaterial({ alpha_mode: e.target.value as MaterialAlphaMode })}
            >
              <option>Opaque</option>
              <option>Mask</option>
              <option>Blend</option>
            </select>
          </label>
          {material.alpha_mode === "Mask" && (
            <SliderField label="alpha cutoff" value={material.alpha_cutoff} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ alpha_cutoff: v })} />
          )}
          <ToggleField label="double-sided" value={material.double_sided} onCommit={(v) => setMaterial({ double_sided: v })} />
          <ToggleField label="cast shadow" value={material.cast_shadow} onCommit={(v) => setMaterial({ cast_shadow: v })} />
          <ToggleField label="receive shadow" value={material.receive_shadow} onCommit={(v) => setMaterial({ receive_shadow: v })} />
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
  } else if (selection?.kind === "look") {
    title = `Look / render · ${props.sceneName}`;
    const look = normalizeLook(project.look);
    const setLook = (patch: Partial<LookSettings>) =>
      void apply({ type: "setLook", look: { ...look, ...patch } });
    const fog = look.fog;
    body = (
      <>
        <label className="field">
          <span>render profile</span>
          <select
            value={look.render_profile}
            onChange={(e) => setLook({ render_profile: e.target.value as RenderProfile })}
          >
            <option value="Preview">preview</option>
            <option value="Standard">standard</option>
            <option value="Film">film</option>
          </select>
        </label>
        <ToggleField label="PBR" value={look.pbr_enabled} onCommit={(v) => setLook({ pbr_enabled: v })} />
        <label className="field">
          <span>tone mapping</span>
          <select
            value={look.tone_mapping}
            onChange={(e) => setLook({ tone_mapping: e.target.value as ToneMapping })}
          >
            <option value="None">none</option>
            <option value="Aces">ACES</option>
            <option value="Reinhard">Reinhard</option>
          </select>
        </label>
        <SliderField label="exposure" value={look.exposure} min={0.1} max={3} step={0.01} onCommit={(v) => setLook({ exposure: v })} />
        <SliderField label="saturation" value={look.saturation} min={0} max={2} step={0.01} onCommit={(v) => setLook({ saturation: v })} />
        <SliderField label="contrast" value={look.contrast} min={0} max={2} step={0.01} onCommit={(v) => setLook({ contrast: v })} />
        <SliderField label="vignette" value={look.vignette} min={0} max={1} step={0.01} onCommit={(v) => setLook({ vignette: v })} />
        {(["lift", "gamma", "gain"] as const).map((group) => (
          <div className="field-row" key={group}>
            <span className="field-group">{group}</span>
            {(["x", "y", "z"] as const).map((axis) => (
              <NumField
                key={axis}
                label={axis}
                value={look[group][axis]}
                step={0.05}
                onCommit={(v) => setLook({ [group]: { ...look[group], [axis]: v } } as Partial<LookSettings>)}
              />
            ))}
          </div>
        ))}
        <h4>Bloom</h4>
        <ToggleField label="bloom" value={look.bloom.enabled} onCommit={(v) => setLook({ bloom: { ...look.bloom, enabled: v } })} />
        {look.bloom.enabled && (
          <>
            <SliderField label="threshold" value={look.bloom.threshold} min={0} max={2} step={0.01} onCommit={(v) => setLook({ bloom: { ...look.bloom, threshold: v } })} />
            <SliderField label="intensity" value={look.bloom.intensity} min={0} max={2} step={0.01} onCommit={(v) => setLook({ bloom: { ...look.bloom, intensity: v } })} />
            <SliderField label="radius" value={look.bloom.radius} min={0.5} max={8} step={0.1} onCommit={(v) => setLook({ bloom: { ...look.bloom, radius: v } })} />
          </>
        )}
        <h4>Fog</h4>
        <ToggleField label="fog" value={fog !== null} onCommit={(v) => setLook({ fog: v ? defaultFog() : null })} />
        {fog && (
          <>
            <label className="field">
              <span>fog mode</span>
              <select
                value={fog.mode}
                onChange={(e) => setLook({ fog: { ...fog, mode: e.target.value as "Linear" | "Exponential" } })}
              >
                <option>Linear</option>
                <option>Exponential</option>
              </select>
            </label>
            <ColorField label="fog color" value={fog.color} onCommit={(color) => setLook({ fog: { ...fog, color } })} />
            <NumField label="fog near" value={fog.near} step={0.5} onCommit={(v) => setLook({ fog: { ...fog, near: v } })} />
            <NumField label="fog far" value={fog.far} step={0.5} onCommit={(v) => setLook({ fog: { ...fog, far: v } })} />
            <NumField label="fog density" value={fog.density} step={0.01} onCommit={(v) => setLook({ fog: { ...fog, density: v } })} />
          </>
        )}
        <p className="muted">
          Applies to {props.isV4 ? `scene ${props.sceneIndex + 1} (${props.sceneName})` : "this project"}.
          Preview profile skips post-processing.
        </p>
      </>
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
        duration_frames: patch.duration_frames ?? props.totalFrames,
      });
    body = (
      <>
        <TextField label="name" value={project.name} onCommit={(name) => settings({ name })} />
        <NumField label="width" value={project.width} onCommit={(v) => settings({ width: Math.round(v) })} />
        <NumField label="height" value={project.height} onCommit={(v) => settings({ height: Math.round(v) })} />
        <NumField label="fps" value={project.fps} onCommit={(v) => settings({ fps: Math.round(v) })} />
        {props.isV4 ? (
          <p className="muted">
            duration {props.totalFrames}f (derived from {props.sceneCount} scene
            {props.sceneCount === 1 ? "" : "s"} minus transition overlaps)
          </p>
        ) : (
          <NumField label="duration frames" value={project.duration_frames} onCommit={(v) => settings({ duration_frames: Math.round(v) })} />
        )}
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
  /** Selected scene as a Project view (entity times scene-local). */
  project: Project;
  totalFrames: number;
  /** Global start of the selected scene; clips are pre-offset. */
  clipOffset: number;
  /** Selected scene duration: clip drag/trim limit in local frames. */
  clipLimit: number;
  sceneBands: { name: string; duration: number; start: number; index: number }[];
  selectedScene: number;
  onSelectScene: (index: number) => void;
  transitions: TransitionSpan[];
  playheadLocal: number;
  playheadScene: string;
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
  const laneWidth = Math.max(600, frameToPx(props.totalFrames, zoom) + 80);
  const step = rulerStep(zoom, project.fps);
  const ticks: number[] = [];
  for (let f = 0; f <= props.totalFrames; f += step) ticks.push(f);

  const snapCandidates = (exclude?: TimelineClip) => [
    props.playhead,
    ...gridCandidates(props.totalFrames, project.fps),
    ...props.sceneBands.flatMap((b) => [b.start, b.start + b.duration]),
    ...props.clips
      .filter((c) => c !== exclude)
      .flatMap((c) => [c.start, c.start + c.duration]),
  ];

  const commitSpan = (clip: TimelineClip, globalSpan: ClipSpan, mode: "move" | "trim") => {
    const index = clip.index;
    const span: ClipSpan = {
      start: globalSpan.start - props.clipOffset,
      duration: globalSpan.duration,
    };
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
    // Clamp in scene-local frames so a clip cannot leave its
    // scene; snap candidates and display stay global.
    const origLocal: ClipSpan = {
      start: orig.start - props.clipOffset,
      duration: orig.duration,
    };
    let current = orig;
    const move = (ev: PointerEvent) => {
      const delta = pxToFrame(ev.clientX - startX, zoom);
      if (mode === "move") {
        const snapped = snapFrame(orig.start + delta, snapCandidates(clip), 4, props.snap);
        const local = clampMove(origLocal, snapped - props.clipOffset, props.clipLimit);
        current = { start: local.start + props.clipOffset, duration: local.duration };
      } else {
        const edgeFrame =
          mode === "left" ? orig.start + delta : orig.start + orig.duration + delta;
        const snapped = snapFrame(edgeFrame, snapCandidates(clip), 4, props.snap);
        const local = clampTrim(
          origLocal,
          mode,
          snapped - props.clipOffset,
          props.clipLimit,
        );
        current = { start: local.start + props.clipOffset, duration: local.duration };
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
      Math.max(0, Math.min(props.totalFrames - 1, pxToFrame(clientX - rect.left, zoom)));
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
          frame {props.playhead} global · local {props.playheadLocal} in{" "}
          {props.playheadScene} · drag clip to move · drag edges to trim · click ruler
          to scrub
        </span>
      </div>
      <div className="timeline-body">
        <div className="track-labels">
          <div className="ruler-label">frame / time</div>
          {props.sceneBands.length > 0 && <div className="scenes-label">Scenes</div>}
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
            {props.sceneBands.length > 0 && (
              <div className="scene-band-row">
                {props.sceneBands.map((band) => (
                  <button
                    key={band.index}
                    className={
                      band.index === props.selectedScene
                        ? "scene-band selected"
                        : "scene-band"
                    }
                    style={{
                      left: frameToPx(band.start, zoom),
                      width: Math.max(24, frameToPx(band.duration, zoom)),
                    }}
                    title={`${band.name} · ${band.start}..${band.start + band.duration}`}
                    onClick={() => props.onSelectScene(band.index)}
                  >
                    {band.index + 1}. {band.name}
                  </button>
                ))}
              </div>
            )}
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
                          title={`${clip.label} · global ${span.start}..${span.start + span.duration} · local ${span.start - props.clipOffset}..${span.start - props.clipOffset + span.duration}`}
                          onPointerDown={(e) => startClipDrag(e, clip)}
                        >
                          <span className="clip-label">{clip.label}</span>
                          {clip.sub && <span className="clip-sub">{clip.sub}</span>}
                        </div>
                      );
                    })}
              </div>
            ))}
            {props.transitions.map((t) => (
              <div
                key={`transition-${t.fromIndex}`}
                className="transition-shade"
                style={{
                  left: frameToPx(t.start, zoom),
                  width: Math.max(2, frameToPx(t.duration, zoom)),
                }}
                title={`${t.kind} overlap · ${t.start}..${t.end}`}
              >
                <span>{t.kind}</span>
              </div>
            ))}
            {props.sceneBands.slice(1).map((band) => (
              <div
                key={`boundary-${band.index}`}
                className="scene-boundary"
                style={{ left: frameToPx(band.start, zoom) }}
                title={`Scene ${band.index + 1} starts at ${band.start}`}
              />
            ))}
            <div className="playhead" style={{ left: frameToPx(props.playhead, zoom) }} />
          </div>
        </div>
      </div>
    </>
  );
}
