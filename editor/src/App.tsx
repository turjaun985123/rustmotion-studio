import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore, type DragEvent as ReactDragEvent, type PointerEvent as ReactPointerEvent, type CSSProperties, type ReactNode } from "react";
import {
  deriveDemoAssets,
  dropEditForAsset,
  uniqueEntityId,
  type AssetInfo,
} from "./assets";
import { bridge, isTauri, type RecentProject } from "./bridge";
import {
  DemoCollab,
  loadAuthor,
  openCommentCount,
  saveAuthor,
  upsertComment,
  type PluginInfo,
  type ReviewComment,
  type TemplateInfo,
} from "./collab";
import type { CommandDef } from "./commands";
import { demoFoxInspect, demoProject } from "./demoProject";
import { applyEditDemo, History } from "./edits";
import { ColorField, NumField, SliderField, TextField, ToggleField, Vec3Fields, colorCss } from "./fields";
import { loadLang, saveLang, translator, type Lang, type Translate } from "./i18n";
import { fitZoomPxPerFrame, playheadFollowScroll } from "./animation";
import {
  ASSET_DRAG_TYPE,
  AnimationPanel,
  CharacterPanel,
  CockpitPanel,
  ContextMenu,
  RigPanel,
  SimulationPanel,
  AssetBrowser,
  CommandPalette,
  CommentsPanel,
  DiffPanel,
  ErrorPanel,
  EventLogPanel,
  KeyframePanel,
  LightsInspector,
  MarkersPanel,
  PluginsPanel,
  ScriptPanel,
  ShortcutsOverlay,
  TemplatesPanel,
  type ContextMenuItem,
  type PaletteItem,
} from "./panels";
import { simulationForProject, validateSimulation } from "./simulation";
import {
  describePanelTranslation,
  translatePanelAction,
  type PanelDispatchContext,
} from "./panelDispatch";
import { buildPanelDispatchContext, packStateFrom } from "./evidenceEfContext";
import {
  TEST_IDS,
  aggregateHealth,
  applyLayoutPreset,
  buildSearchIndex,
  contextSuggestions,
  decideApproval,
  diagnosticsText,
  directionFor,
  emptyRenderQueue,
  enqueueRenderJob,
  historyFromEvents,
  jumpPlan,
  makeStructuredError,
  parseAppearance,
  parseBindings,
  parseLayout,
  parseUsage,
  rankCommands,
  rebindShortcut,
  recordCommandUse,
  requestApproval,
  resetWorkspace,
  serializeAppearance,
  serializeBindings,
  serializeLayout,
  serializeUsage,
  themeCssVars,
  toggleFavorite,
  transitionRenderJob,
  type AgentEvent,
  type ApprovalRequest,
  type Appearance,
  type CommandUsage,
  type Diagnostic,
  type LayoutPresetName,
  type LayoutState,
  type RenderAction,
  type RenderQueue,
  type SearchEntity,
  type ShortcutBindings,
} from "./workflows";
import {
  FpsMeter,
  PreviewCache,
  PreviewScheduler,
  prefetchFrames,
  previewCacheKey,
  type FpsStats,
} from "./preview";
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
  componentKindName,
  evaluateEditorNodes,
  filterNodeTreeByTag,
  flattenNodeTree,
  formatVec3,
  nodeKindLabel,
  normalizeNode,
  subtreeUids,
} from "./nodes";
import { toScriptResult, type ScriptResult } from "./script";
import {
  clickSelect,
  defaultViewportState,
  defaultVisibility,
  pointerToNdc,
  type ViewportState,
  type VisibilityMap,
} from "./viewport";
import { VP_ASPECT, ViewportOverlay, ViewportPanel, vpNodes } from "./viewportPanel";
import { ImportWizardPanel } from "./assetsPanel";
import { WebPanel } from "./webPanel";
import { FinishingPanel } from "./finishingPanel";
import { AgentPanel } from "./panelAgent";
import { PerfPanel } from "./panelPerf";
import { PipelinePanel } from "./panelPipeline";
import { PluginPanel } from "./panelPlugin";
import { ProductionPanel } from "./panelProduction";
import { ProofPanel } from "./panelProof";
import { RenderPanel } from "./panelRender";
import { RigPanel as PackRigPanel } from "./panelRig";
import { ScriptPanel as PackScriptPanel } from "./panelScript";
import { SecurityPanel } from "./panelSecurity";
import { TrustPanel } from "./panelTrust";
import { WebRuntimePanel } from "./panelWeb";
import { EfSurfacePanel } from "./efSurfacePanel";
import { Wave8Panel } from "./panelWave8";
import { EditorStore, shouldAutosave } from "./store";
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
  MATERIAL_PRESETS,
  MATERIAL_PRESET_VALUES,
  type Color,
  type Edit,
  type FullMaterial,
  type InspectReport,
  type LookSettings,
  type Marker,
  type MaterialAlphaMode,
  type Project,
  type Region,
  type RenderProfile,
  type Selection,
  type SessionState,
  type ToneMapping,
  type BloomQuality,
  type DebugView,
  type EnvironmentPreset,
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

/** Load a persisted cockpit preference with parse validation;
 * storage failures (private mode, demo iframe) fall back clean. */
function loadPref<T>(key: string, parse: (text: string | null) => T): T {
  try {
    return parse(localStorage.getItem(key));
  } catch {
    return parse(null);
  }
}

function savePref(key: string, text: string): void {
  try {
    localStorage.setItem(key, text);
  } catch {
    // Preference simply will not persist.
  }
}

export default function App() {
  const tauri = isTauri();
  const historyRef = useRef(new History());
  // Phase E: last pack_state seen from a pack_command outcome;
  // the real source for pipeline job specs + plugin lifecycle
  // in panel dispatch context (never invented in this shell).
  const packStateRef = useRef<unknown>(undefined);
  // Typed command/event store: project, selection, playhead,
  // playback, dirty/undo state and the session event log all
  // live here; every mutation dispatches through it. Local UI
  // state (panel sizes, zoom, snap) stays in React state.
  const storeRef = useRef<EditorStore | null>(null);
  if (storeRef.current === null) {
    const patchFromSession = (state: SessionState) => ({
      project: state.project,
      dirty: state.dirty,
      canUndo: state.can_undo,
      canRedo: state.can_redo,
      validation: state.validation,
      projectDir: state.project_dir,
      recovery: state.recovery ?? null,
    });
    storeRef.current = new EditorStore(demoProject, {
      applyEdit: async (edit, state) => {
        if (tauri) return patchFromSession(await bridge.applyEdit(edit));
        const next = applyEditDemo(state.project, edit);
        historyRef.current.push(state.project);
        return {
          project: next,
          dirty: true,
          canUndo: historyRef.current.canUndo,
          canRedo: historyRef.current.canRedo,
        };
      },
      undo: async (state) => {
        if (tauri) return patchFromSession(await bridge.undo());
        const previous = historyRef.current.undo(state.project);
        if (!previous) return null;
        return {
          project: previous,
          dirty: true,
          canUndo: historyRef.current.canUndo,
          canRedo: historyRef.current.canRedo,
        };
      },
      redo: async (state) => {
        if (tauri) return patchFromSession(await bridge.redo());
        const next = historyRef.current.redo(state.project);
        if (!next) return null;
        return {
          project: next,
          dirty: true,
          canUndo: historyRef.current.canUndo,
          canRedo: historyRef.current.canRedo,
        };
      },
    });
  }
  const store = storeRef.current;
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const project = state.project;
  const dirty = state.dirty;
  const canUndo = state.canUndo;
  const canRedo = state.canRedo;
  const validation = state.validation;
  const projectDir = state.projectDir;
  const playhead = state.playhead;
  const playing = state.playing;
  const selection = state.selection;
  const setPlayhead = useCallback(
    (frame: number) => void store.dispatch({ type: "seek", frame }),
    [store],
  );
  const setSelection = useCallback(
    (sel: Selection) => void store.dispatch({ type: "select", selection: sel }),
    [store],
  );
  const setPlaying = useCallback(
    (value: boolean | ((p: boolean) => boolean)) =>
      void store.dispatch({
        type: typeof value === "function" ? "togglePlay" : value ? "play" : "pause",
      }),
    [store],
  );

  const [lang, setLang] = useState<Lang>(() => loadLang());
  const t = useMemo(() => translator(lang), [lang]);
  const [pathInput, setPathInput] = useState("projects/examples/fox-dialogue");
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
  const [previewRevision, setPreviewRevision] = useState(-1);
  const [adapterName, setAdapterName] = useState("");
  const [profile, setProfile] = useState<RenderProfile>("Standard");
  const [guides, setGuides] = useState(true);
  const [vpZoom, setVpZoom] = useState(1);
  const [vpPan, setVpPan] = useState({ x: 0, y: 0 });
  const [fpsStats, setFpsStats] = useState<FpsStats>({ fps: 0, dropped: 0, frames: 0 });
  const [inspect, setInspect] = useState<InspectReport | null>(null);
  const [exportOutput, setExportOutput] = useState("output/fox-dialogue.mp4");
  const [exportQuality, setExportQuality] = useState("standard");
  const [exportProgress, setExportProgress] = useState("");
  const [leftWidth, setLeftWidth] = useState(248);
  const [rightWidth, setRightWidth] = useState(304);
  const [bottomHeight, setBottomHeight] = useState(332);
  // Wave 18: the asset import wizard is the default bottom
  // tab so the staged plan/matrix/credits are visible on
  // load (CI screenshot gate asserts size only); cockpit
  // remains one click away.
  const [bottomTab, setBottomTab] = useState<
    | "assets"
    | "cockpit"
    | "comments"
    | "character"
    | "simulation"
    | "rig"
    | "animation"
    | "keyframes"
    | "activity"
    | "markers"
    | "diff"
    | "templates"
    | "plugins"
    | "script"
    | "viewport"
    | "web"
    | "finishing"
    | "packs"
  >("finishing");
  const [vpState, setVpState] = useState<ViewportState>(() => {
    const base = defaultViewportState();
    base.camera = { ...base.camera, target: { x: 0, y: 0.7, z: 0 }, yaw: 0.55, pitch: 0.32, distance: 7.5 };
    base.bookmarks = [{ name: "hero", shot: "opening", camera: base.camera }];
    return base;
  });
  const [vpSelectedUids, setVpSelectedUids] = useState<string[]>(["node-fox"]);
  const [vpVisibility, setVpVisibility] = useState<VisibilityMap>({});
  const [comments, setComments] = useState<ReviewComment[]>([]);
  const [templates, setTemplates] = useState<TemplateInfo[]>([]);
  const [plugins, setPlugins] = useState<PluginInfo[]>([]);
  const [author, setAuthor] = useState<string>(() => loadAuthor());
  const [reviewReport, setReviewReport] = useState<string | null>(null);
  const demoCollabRef = useRef<DemoCollab | null>(null);
  if (demoCollabRef.current === null) demoCollabRef.current = new DemoCollab();
  const reviewMode = state.reviewMode;
  const [bottomOpen, setBottomOpen] = useState(true);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [tauriAssets, setTauriAssets] = useState<AssetInfo[] | null>(null);
  const [recent, setRecent] = useState<RecentProject[]>([]);
  // Wave 17 cockpit state. Persisted prefs load through the pure
  // parse validators in workflows.ts; queue/approvals are session
  // state (honest local models, not backend jobs).
  const [usage, setUsage] = useState<CommandUsage>(() =>
    loadPref("rustmotion-cockpit-usage", parseUsage),
  );
  const [layout, setLayout] = useState<LayoutState>(() =>
    loadPref("rustmotion-cockpit-layout", parseLayout),
  );
  const [appearance, setAppearance] = useState<Appearance>(() =>
    loadPref("rustmotion-cockpit-appearance", parseAppearance),
  );
  const [bindings, setBindings] = useState<ShortcutBindings>(() =>
    loadPref("rustmotion-cockpit-bindings", parseBindings),
  );
  const [renderQueue, setRenderQueue] = useState<RenderQueue>(() => emptyRenderQueue());
  const [approvals, setApprovals] = useState<ApprovalRequest[]>([]);
  const [contextMenu, setContextMenu] = useState<{
    x: number;
    y: number;
    items: ContextMenuItem[];
  } | null>(null);
  useEffect(() => savePref("rustmotion-cockpit-usage", serializeUsage(usage)), [usage]);
  useEffect(() => savePref("rustmotion-cockpit-layout", serializeLayout(layout)), [layout]);
  useEffect(
    () => savePref("rustmotion-cockpit-appearance", serializeAppearance(appearance)),
    [appearance],
  );
  useEffect(
    () => savePref("rustmotion-cockpit-bindings", serializeBindings(bindings)),
    [bindings],
  );
  const previewCacheRef = useRef(new PreviewCache<string>(48));
  const previewSchedulerRef = useRef(new PreviewScheduler<{ img: string; adapter: string }>());
  const fpsMeterRef = useRef(new FpsMeter(30));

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
  // Keep backend order: update/delete edits address markers by
  // index into this array.
  const markers = project.markers ?? [];
  const regions = project.regions ?? [];
  const assets = useMemo(
    () => (tauri && tauriAssets ? tauriAssets : deriveDemoAssets(project)),
    [tauri, tauriAssets, project],
  );
  const lookProfile = normalizeLook(viewProject.look).render_profile;

  // Preview profile defaults to the scene look's render profile.
  useEffect(() => {
    setProfile(lookProfile);
  }, [lookProfile]);

  // Keep scene selection and playhead inside the sequence after
  // edits that shrink it (delete scene, undo, open project...).
  useEffect(() => {
    if (selectedScene > count - 1) setSelectedScene(count - 1);
    if (playhead > Math.max(0, totalFrames - 1)) {
      setPlayhead(Math.max(0, totalFrames - 1));
    }
  }, [count, totalFrames, selectedScene, playhead, setPlayhead]);

  const fail = useCallback(
    (e: unknown, code = "E_EDIT") => {
      const message = e instanceof Error ? e.message : String(e);
      setStatus(`Error: ${message}`);
      void store.dispatch({ type: "reportError", code, message });
    },
    [store],
  );

  const refreshAssets = useCallback(async () => {
    if (!tauri) return;
    try {
      setTauriAssets(await bridge.listAssets());
    } catch {
      // No project open yet; asset browser falls back to derived.
    }
  }, [tauri]);

  const adoptState = useCallback(
    (session: SessionState, summary = "Opened project") => {
      void store.dispatch({ type: "adoptSession", session, summary });
      setPlayhead(
        Math.min(store.getState().playhead, Math.max(0, totalDuration(session.project) - 1)),
      );
      void refreshAssets();
    },
    [store, setPlayhead, refreshAssets],
  );

  const apply = useCallback(
    async (edit: Edit) => {
      if (store.getState().reviewMode) {
        // Store dispatch also guards; this gives the user a
        // visible reason instead of a silent no-op.
        setStatus("Review mode: edits are locked (press R to exit).");
        await store.dispatch({ type: "edit", edit });
        return;
      }
      try {
        await store.dispatch({ type: "edit", edit });
        setStatus(`Applied ${edit.type}.`);
        void refreshAssets();
      } catch (e) {
        fail(e);
      }
    },
    [store, fail, refreshAssets],
  );

  const undo = useCallback(async () => {
    try {
      await store.dispatch({ type: "undo" });
    } catch (e) {
      fail(e);
    }
  }, [store, fail]);

  const redo = useCallback(async () => {
    try {
      await store.dispatch({ type: "redo" });
    } catch (e) {
      fail(e);
    }
  }, [store, fail]);

  const downloadDemoJson = useCallback(() => {
    const blob = new Blob([JSON.stringify(store.getState().project, null, 2)], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${store.getState().project.name}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }, [store]);

  const save = useCallback(async () => {
    if (store.getState().reviewMode) {
      setStatus("Review mode: edits are locked (press R to exit).");
      return;
    }
    try {
      if (tauri) {
        adoptState(await bridge.saveProject(), "Saved project");
        setStatus("Saved project.ron (atomic write).");
      } else {
        downloadDemoJson();
        setStatus("Demo save: downloaded project JSON (Tauri saves RON).");
      }
      await store.dispatch({ type: "markSaved", at: Date.now() });
    } catch (e) {
      fail(e, "E_SAVE");
    }
  }, [tauri, adoptState, downloadDemoJson, store, fail]);

  const saveAs = useCallback(async () => {
    if (store.getState().reviewMode) {
      setStatus("Review mode: edits are locked (press R to exit).");
      return;
    }
    if (!tauri) {
      downloadDemoJson();
      await store.dispatch({ type: "markSaved", at: Date.now() });
      setStatus("Demo save-as: downloaded project JSON (Tauri copies the project + assets).");
      return;
    }
    const path = window.prompt("Save project as (directory path; assets are copied):", pathInput);
    if (!path) return;
    try {
      adoptState(await bridge.saveProjectAs(path), `Saved as ${path}`);
      await store.dispatch({ type: "markSaved", at: Date.now() });
      setPathInput(path);
      setStatus(`Saved as ${path} (project + assets copied).`);
    } catch (e) {
      fail(e, "E_SAVE");
    }
  }, [tauri, downloadDemoJson, store, pathInput, adoptState, fail]);

  const requestPreview = useCallback(
    async (frame: number, prof: RenderProfile = profile) => {
      if (!tauri) return;
      const revision = store.getState().revision;
      const key = previewCacheKey(frame, prof, revision);
      const cached = previewCacheRef.current.get(key);
      if (cached) {
        setPreviewImg(cached);
        setPreviewRevision(revision);
        return;
      }
      try {
        const { value, stale } = await previewSchedulerRef.current.request(key, async () => {
          const preview = await bridge.previewFrame(frame, prof);
          return {
            img: `data:image/png;base64,${preview.png_base64}`,
            adapter: `${preview.adapter.name} (${preview.adapter.backend})`,
          };
        });
        previewCacheRef.current.set(key, value.img);
        if (!stale) {
          setPreviewImg(value.img);
          setAdapterName(value.adapter);
          setPreviewRevision(revision);
        }
        // Prefetch neighbours into the cache (fire and forget).
        for (const neighbour of prefetchFrames(frame, totalFrames)) {
          const nKey = previewCacheKey(neighbour, prof, revision);
          if (!previewCacheRef.current.has(nKey)) {
            void bridge
              .previewFrame(neighbour, prof)
              .then((p) =>
                previewCacheRef.current.set(
                  nKey,
                  `data:image/png;base64,${p.png_base64}`,
                ),
              )
              .catch(() => undefined);
          }
        }
      } catch (e) {
        fail(e, "E_PREVIEW");
      }
    },
    [tauri, profile, store, totalFrames, fail],
  );

  // Playback: advance through the store (loop region aware) and
  // measure achieved fps / dropped frames.
  useEffect(() => {
    if (!playing) return;
    fpsMeterRef.current.setTargetFps(project.fps);
    fpsMeterRef.current.reset();
    const timer = setInterval(() => {
      setFpsStats(fpsMeterRef.current.frame(performance.now()));
      void store.dispatch({ type: "tick", totalFrames });
    }, 1000 / Math.max(1, project.fps));
    return () => clearInterval(timer);
  }, [playing, project.fps, totalFrames, store]);

  useEffect(() => {
    if (tauri && playing) void requestPreview(playhead);
  }, [tauri, playing, playhead, requestPreview]);

  // Autosave every 30s while dirty (Tauri only). The indicator
  // never claims safety the autosave has not actually provided.
  useEffect(() => {
    if (!tauri) return;
    const timer = setInterval(() => {
      const s = store.getState();
      if (
        shouldAutosave({
          tauri,
          dirty: s.dirty,
          now: Date.now(),
          lastAutosaveAt: s.lastAutosaveAt,
        })
      ) {
        void bridge
          .writeAutosave()
          .then(() => store.dispatch({ type: "markAutosaved", at: Date.now() }))
          .catch((e: unknown) => fail(e, "E_AUTOSAVE"));
      }
    }, 5000);
    return () => clearInterval(timer);
  }, [tauri, store, fail]);

  useEffect(() => {
    if (!tauri) return;
    void bridge
      .listRecent()
      .then(setRecent)
      .catch(() => undefined);
    void refreshAssets();
  }, [tauri, refreshAssets]);

  // Wave 5 collab data: bridge in Tauri, DemoCollab sample data
  // in the browser demo (labelled DEMO in every panel).
  const refreshCollab = useCallback(async () => {
    if (!tauri) {
      const demo = demoCollabRef.current!;
      setComments(demo.listComments());
      setTemplates(demo.listTemplates());
      setPlugins(demo.listPlugins());
      return;
    }
    // allSettled: comments may legitimately fail before a
    // project is open; templates/plugins should still list.
    const [nextComments, nextTemplates, nextPlugins] = await Promise.allSettled([
      bridge.listComments(),
      bridge.listTemplates(),
      bridge.listPlugins(),
    ]);
    if (nextComments.status === "fulfilled") setComments(nextComments.value);
    else if (store.getState().projectDir) fail(nextComments.reason, "E_COLLAB");
    if (nextTemplates.status === "fulfilled") setTemplates(nextTemplates.value);
    if (nextPlugins.status === "fulfilled") setPlugins(nextPlugins.value);
  }, [tauri, fail, store]);

  useEffect(() => {
    void refreshCollab();
  }, [refreshCollab, projectDir]);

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
      void store.dispatch({
        type: "resetProject",
        project: demoProject,
        summary: "Demo reset to bundled fox-dialogue",
      });
      setSelectedScene(0);
      setPlayhead(50);
      setSelection({ kind: "dialogue", index: 0 });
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

  // Wave 17: every export enqueues a render-queue job first. In
  // demo mode the job is honestly blocked (no renderer here); in
  // Tauri mode bridge progress events feed the job log/progress.
  const runExportJob = async (jobId: string) => {
    if (!tauri) {
      setRenderQueue((queue) =>
        transitionRenderJob(queue, jobId, {
          type: "block",
          message: "Demo mode: MP4 export needs the Tauri app (FFmpeg + renderer).",
        }),
      );
      setStatus("Demo mode: MP4 export needs the Tauri app (FFmpeg + renderer).");
      return;
    }
    setRenderQueue((queue) => transitionRenderJob(queue, jobId, { type: "start" }));
    let unlisten: (() => void) | undefined;
    try {
      unlisten = await bridge.onExportProgress((p) => {
        setExportProgress(`${p.stage}: ${p.message}`);
        const percent = /(\d+(?:\.\d+)?)%/.exec(p.message);
        setRenderQueue((queue) =>
          transitionRenderJob(queue, jobId, {
            type: "progress",
            progress: percent ? Number(percent[1]) / 100 : 0,
            message: `${p.stage}: ${p.message}`,
          }),
        );
      });
      const outcome = await bridge.exportMp4(exportOutput, exportQuality);
      setExportProgress("");
      setRenderQueue((queue) =>
        transitionRenderJob(queue, jobId, {
          type: "complete",
          message: `Exported ${outcome.output}`,
        }),
      );
      setStatus(
        outcome.validation_failures.length === 0
          ? `Exported ${outcome.output} (${outcome.probe.duration_seconds.toFixed(2)}s, adapter ${outcome.adapter.name}).`
          : `Exported with validation failures: ${outcome.validation_failures.join("; ")}`,
      );
    } catch (e) {
      setRenderQueue((queue) =>
        transitionRenderJob(queue, jobId, {
          type: "fail",
          message: e instanceof Error ? e.message : String(e),
        }),
      );
      fail(e, "E_EXPORT");
    } finally {
      unlisten?.();
    }
  };

  const exportMp4 = async () => {
    const jobId = `export-${Date.now()}`;
    setRenderQueue((queue) =>
      enqueueRenderJob(
        queue,
        { id: jobId, label: `Export MP4 (${exportQuality})`, output: exportOutput },
        Date.now(),
      ),
    );
    await runExportJob(jobId);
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
        // Wave 4: markers/regions are project-level (global
        // frames); setLights/setTrackKeys/add* fall through to
        // the inScene wrapper like other scene-content edits.
        "addMarker", "updateMarker", "deleteMarker",
        "addRegion", "updateRegion", "deleteRegion",
        // Wave 9: prefab definitions are project-global; node
        // edits fall through to the inScene wrapper.
        "addPrefab", "deletePrefab",
        // Wave 11: material library is project-global.
        "setMaterialLibrary",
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
      if (
        e.type === "setObjectTransform" ||
        e.type === "setObjectColor" ||
        e.type === "setObjectMaterial" ||
        e.type === "setObjectMaterialFull" ||
        e.type === "setObjectMaterialInstance"
      ) {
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
    if (selection?.kind === "node") {
      void applyInScene({ type: "duplicateNode", uid: selection.uid });
      return;
    }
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
    if (selection?.kind === "node") {
      void applyInScene({
        type: "deleteNode",
        uid: selection.uid,
        cascade: false,
      });
      setSelection(null);
      return;
    }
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
    if (store.getState().reviewMode) {
      setStatus("Review mode: edits are locked (press R to exit).");
      return;
    }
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
    if (store.getState().reviewMode) {
      setStatus("Review mode: edits are locked (press R to exit).");
      return;
    }
    const row = sceneRows[index];
    const overlap = transitionAfter(project, index)?.duration_frames ?? 0;
    void apply({ type: "duplicateScene", index });
    setSelectedScene(index + 1);
    setPlayhead(row.start + row.duration - overlap);
    setSelection({ kind: "scene", index: index + 1 });
  };
  const deleteSceneAt = (index: number) => {
    if (store.getState().reviewMode) {
      setStatus("Review mode: edits are locked (press R to exit).");
      return;
    }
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
    if (store.getState().reviewMode) {
      setStatus("Review mode: edits are locked (press R to exit).");
      return;
    }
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

  // ---- Wave 4: markers, regions, assets, palette, keys --------

  const addMarkerAtPlayhead = useCallback(() => {
    const name = `Marker ${(project.markers?.length ?? 0) + 1}`;
    void apply({
      type: "addMarker",
      name,
      frame: playhead,
      color: { r: 1, g: 0.7, b: 0.25, a: 1 },
    });
    setStatus(`Marker "${name}" at frame ${playhead}.`);
  }, [apply, playhead, project.markers]);

  const addRegionFromRange = useCallback(() => {
    const { inPoint, outPoint } = store.getState();
    const start =
      inPoint !== null && outPoint !== null && outPoint > inPoint ? inPoint : playhead;
    const end =
      inPoint !== null && outPoint !== null && outPoint > inPoint
        ? outPoint
        : Math.min(totalFrames, playhead + Math.max(1, project.fps) * 2);
    if (end <= start) {
      setStatus("Region needs end after start; move the playhead or set I/O points.");
      return;
    }
    const name = `Region ${regions.length + 1}`;
    void apply({
      type: "addRegion",
      name,
      start_frame: start,
      end_frame: end,
      color: { r: 0.4, g: 0.85, b: 1, a: 1 },
    });
  }, [apply, playhead, project.fps, regions.length, store, totalFrames]);

  const toggleLoopRegion = useCallback(() => {
    const current = store.getState().loopRegion;
    if (current) {
      void store.dispatch({ type: "setLoopRegion", region: null });
      setStatus("Loop region off.");
      return;
    }
    const { inPoint, outPoint } = store.getState();
    const containing =
      regions.find((r) => playhead >= r.start_frame && playhead < r.end_frame) ??
      regions[0];
    if (containing) {
      void store.dispatch({
        type: "setLoopRegion",
        region: {
          start: containing.start_frame,
          end: containing.end_frame,
          label: containing.name,
        },
      });
      setStatus(`Looping region "${containing.name}".`);
    } else if (inPoint !== null && outPoint !== null && outPoint > inPoint) {
      void store.dispatch({
        type: "setLoopRegion",
        region: { start: inPoint, end: outPoint, label: "In/Out" },
      });
      setStatus("Looping in/out range.");
    } else {
      setStatus("No region to loop; add a region or set I/O points first.");
    }
  }, [playhead, regions, store]);

  const jumpMarker = useCallback(
    (direction: -1 | 1) => {
      const frames = markers.map((m) => m.frame).sort((a, b) => a - b);
      const target =
        direction === 1
          ? frames.find((f) => f > playhead)
          : [...frames].reverse().find((f) => f < playhead);
      if (target === undefined) {
        setStatus(direction === 1 ? "No later marker." : "No earlier marker.");
        return;
      }
      setPlayhead(target);
    },
    [markers, playhead, setPlayhead],
  );

  const importAssetPrompt = useCallback(async () => {
    if (!tauri) {
      setStatus(
        "Demo mode: importing copies a file into the project — that needs the Tauri app. Drag an asset onto the timeline to place it.",
      );
      return;
    }
    const source = window.prompt("Import asset (source file path; it is copied into the project):");
    if (!source) return;
    try {
      const outcome = await bridge.importAsset(source);
      adoptState(outcome.state, `Imported ${outcome.asset.path}`);
      setStatus(`Imported ${outcome.asset.path} (copied into project).`);
    } catch (e) {
      fail(e, "E_ASSET");
    }
  }, [tauri, adoptState, fail]);

  const relinkAssetPrompt = useCallback(
    async (asset: AssetInfo) => {
      if (!tauri) {
        setStatus("Demo mode: relinking needs the Tauri app (real files on disk).");
        return;
      }
      const source = window.prompt(`Relink ${asset.path} to which file? (copied into project)`);
      if (!source) return;
      try {
        const outcome = await bridge.relinkAsset(asset.path, source);
        adoptState(outcome.state, `Relinked ${asset.path}`);
        setStatus(`Relinked ${asset.path}.`);
      } catch (e) {
        fail(e, "E_ASSET");
      }
    },
    [tauri, adoptState, fail],
  );

  /** Asset dropped on the timeline at a global frame. */
  const dropAssetOnTimeline = useCallback(
    (payload: { id: string; path: string; kind: string }, globalFrame: number) => {
      const localFrame = Math.max(0, globalFrame - (starts[sceneIndex] ?? 0));
      const taken = [
        ...viewProject.characters.map((c) => c.id),
        ...viewProject.audio_clips.map((c) => c.id),
        ...viewProject.layers.map((l) => l.id),
      ];
      const edit = dropEditForAsset(
        { id: payload.id, path: payload.path, kind: payload.kind },
        localFrame,
        {
          id: uniqueEntityId(payload.id, taken),
          durationFrames: Math.max(1, project.fps) * 3,
        },
      );
      if (!edit) {
        setStatus(`Assets of kind "${payload.kind}" have no timeline placement.`);
        return;
      }
      void applyInScene(edit);
    },
    [applyInScene, project.fps, sceneIndex, starts, viewProject],
  );

  /** OS files dropped on the window. */
  const onWindowDrop = useCallback(
    async (e: ReactDragEvent) => {
      e.preventDefault();
      const files = [...e.dataTransfer.files];
      if (files.length === 0) return;
      const paths = files
        .map((f) => (f as File & { path?: string }).path)
        .filter((p): p is string => typeof p === "string" && p.length > 0);
      if (tauri && paths.length === files.length) {
        for (const path of paths) {
          try {
            const outcome = await bridge.importAsset(path);
            adoptState(outcome.state, `Imported ${outcome.asset.path}`);
          } catch (err) {
            fail(err, "E_ASSET");
          }
        }
        setStatus(`Imported ${paths.length} dropped file(s) (copied into project).`);
      } else if (tauri) {
        setStatus(
          `Dropped: ${files.map((f) => f.name).join(", ")} — the webview did not expose file paths, so use Import and paste the path.`,
        );
      } else {
        setStatus(
          `Demo mode: dropped ${files.map((f) => f.name).join(", ")} (import needs Tauri).`,
        );
      }
    },
    [tauri, adoptState, fail],
  );

  const toggleLanguage = useCallback(() => {
    setLang((current) => {
      const next: Lang = current === "en" ? "bn" : "en";
      saveLang(next);
      return next;
    });
  }, []);

  // ---- Wave 5: comments / review / diff / templates / plugins ---

  const toggleReviewMode = useCallback(() => {
    const enabled = !store.getState().reviewMode;
    void store.dispatch({ type: "setReviewMode", enabled });
    setStatus(
      enabled
        ? "Review mode on: edits locked, navigation and comments work (R to exit)."
        : "Review mode off: editing enabled.",
    );
    if (enabled) {
      setBottomOpen(true);
      setBottomTab("comments");
    }
  }, [store]);

  const changeAuthor = useCallback((next: string) => {
    setAuthor(next);
    saveAuthor(next);
  }, []);

  /** Entity uid for the current selection, when it has one, so a
   * new comment can pin to the selected clip/entity. */
  const selectedEntityUid = useCallback((): string | null => {
    if (!selection) return null;
    if ("index" in selection) {
      const lists: Record<string, { uid?: string }[]> = {
        action: viewProject.actions,
        audio: viewProject.audio_clips,
        dialogue: viewProject.dialogue,
        cue: viewProject.subtitle_cues,
        layer: viewProject.layers,
      };
      return lists[selection.kind]?.[selection.index]?.uid ?? null;
    }
    if (selection.kind === "object") {
      return viewProject.objects.find((o) => o.id === selection.id)?.uid ?? null;
    }
    if (selection.kind === "character") {
      return viewProject.characters.find((c) => c.id === selection.id)?.uid ?? null;
    }
    if (selection.kind === "node") return selection.uid;
    return null;
  }, [selection, viewProject]);

  const addComment = useCallback(
    async (body: string) => {
      const input = {
        author,
        body,
        frame: playhead,
        entityUid: selectedEntityUid(),
      };
      try {
        const created = tauri
          ? await bridge.addComment(input)
          : demoCollabRef.current!.addComment(input);
        setComments((current) => upsertComment(current, created));
        setStatus(`Comment added at frame ${playhead}${tauri ? "" : " (demo)"}.`);
      } catch (e) {
        fail(e, "E_COMMENT");
      }
    },
    [author, playhead, selectedEntityUid, tauri, fail],
  );

  const replyComment = useCallback(
    async (id: string, body: string) => {
      try {
        const updated = tauri
          ? await bridge.replyComment(id, author, body)
          : demoCollabRef.current!.reply(id, author, body);
        setComments((current) => upsertComment(current, updated));
      } catch (e) {
        fail(e, "E_COMMENT");
      }
    },
    [author, tauri, fail],
  );

  const resolveComment = useCallback(
    async (id: string, resolved: boolean) => {
      try {
        const updated = tauri
          ? await bridge.resolveComment(id, author, resolved)
          : demoCollabRef.current!.resolve(id, author, resolved);
        setComments((current) => upsertComment(current, updated));
        setStatus(resolved ? "Comment resolved." : "Comment reopened.");
      } catch (e) {
        fail(e, "E_COMMENT");
      }
    },
    [author, tauri, fail],
  );

  const showReviewReport = useCallback(async () => {
    try {
      const report = tauri
        ? await bridge.reviewReport()
        : demoCollabRef.current!.reviewReport(project.name);
      setReviewReport((current) => (current === report ? null : report));
      setStatus("Review report (markdown) shown in the comments panel.");
    } catch (e) {
      fail(e, "E_COMMENT");
    }
  }, [tauri, project.name, fail]);

  const runDiff = useCallback(
    async (otherPath: string) => {
      const diff = tauri
        ? await bridge.projectDiff(otherPath)
        : demoCollabRef.current!.diff(otherPath);
      setStatus(
        `Diff vs ${otherPath}: +${diff.summary.added} −${diff.summary.removed} ~${diff.summary.changed}${tauri ? "" : " (demo)"}.`,
      );
      return diff;
    },
    [tauri],
  );

  const instantiateTemplate = useCallback(
    async (args: { id: string; dest: string; variables: Record<string, string> }) => {
      const outcome = tauri
        ? await bridge.instantiateTemplate(args)
        : demoCollabRef.current!.instantiate(args);
      setStatus(
        `Created project from template at ${outcome.path}${tauri ? "" : " (demo — nothing written)"}.`,
      );
      void store.dispatch({
        type: "log",
        kind: "session",
        summary: `Template ${args.id} instantiated at ${outcome.path}`,
      });
      return outcome;
    },
    [tauri, store],
  );

  const runPlugin = useCallback(
    async (id: string) => {
      const outcome = tauri
        ? await bridge.runPlugin(id)
        : demoCollabRef.current!.runPlugin(id);
      setStatus(`Plugin ${id} finished${tauri ? "" : " (demo)"}.`);
      return outcome.output;
    },
    [tauri],
  );

  // Wave 7: RMScript. A real run adopts the returned session
  // state like any other edit; a dry-run must leave the editor
  // untouched, so its state is deliberately not adopted (the
  // bridge returns the unchanged session for dry runs). Demo
  // mode rejects inside bridge.runScript with a labelled
  // message; review mode locks Run but allows Dry-run. Errors
  // propagate to the panel, which renders the Rust line/col
  // message verbatim.
  const runScript = useCallback(
    async (source: string, dryRun: boolean): Promise<ScriptResult> => {
      if (!dryRun && store.getState().reviewMode) {
        throw new Error(
          "Review mode: edits are locked (press R to exit); dry-run still works.",
        );
      }
      const outcome = await bridge.runScript(source, dryRun);
      if (!outcome.dry_run) {
        adoptState(outcome.state, `RMScript applied ${outcome.edits_applied} edit(s)`);
      }
      setStatus(
        outcome.dry_run
          ? `RMScript dry-run: ${outcome.edits_applied} edit(s) would apply; project unchanged.`
          : `RMScript applied ${outcome.edits_applied} edit(s).`,
      );
      return toScriptResult(outcome);
    },
    [adoptState, store],
  );

  // Pack panels (D06): onDispatch is wired only in Tauri
  // mode; in the browser demo panels receive no onDispatch
  // and render as labelled read-only previews. Phase D:
  // panelDispatch.translatePanelAction is the single
  // translation table (faithful + context + blocked). The
  // context supplied here is only real state: project
  // name/duration/fps from this shell, plus pipeline job
  // specs and plugin lifecycle states extracted from the
  // last pack_state a pack_command outcome carried
  // (evidenceEfContext; grant-first plugins with lifecycle
  // null still block with missing_context instead of
  // inventing arguments). A
  // production delivery asks through a real confirmation
  // dialog; the translator never synthesizes confirm args
  // from the click itself.
  const packDispatch = useCallback(
    (command: string, args?: Readonly<Record<string, unknown>>) => {
      const run = async () => {
        const context: PanelDispatchContext = buildPanelDispatchContext({
          sessionState: packStateRef.current,
          project: {
            name: project.name,
            durationFrames: totalFrames,
            fps: project.fps,
          },
        }).context;
        let translation = translatePanelAction(command, args ?? {}, context);
        if (
          translation.kind === "blocked" &&
          translation.code === "confirmation_required" &&
          window.confirm(translation.reason)
        ) {
          translation = translatePanelAction(command, args ?? {}, {
            ...context,
            confirmations: { productionDelivery: true },
          });
        }
        if (translation.kind === "pack") {
          const out = await bridge.packCommand(translation.command, translation.args);
          const seenPackState = packStateFrom(out);
          if (seenPackState !== undefined) {
            packStateRef.current = seenPackState;
          }
          const actuation = out.actuation as
            | { actuated?: boolean; duplicate?: boolean }
            | undefined;
          setStatus(
            `${describePanelTranslation(translation, lang)} ` +
              (actuation?.duplicate
                ? "Duplicate plan; state unchanged."
                : `Actuated (plan ${String(out.plan_digest ?? "")}).`),
          );
          return;
        }
        if (translation.kind === "script") {
          await runScript(translation.source, translation.dryRun);
          return;
        }
        setStatus(describePanelTranslation(translation, lang));
      };
      run().catch((error: unknown) =>
        setStatus(
          `Pack command failed: ${error instanceof Error ? error.message : String(error)}`,
        ),
      );
    },
    [lang, project.fps, project.name, runScript, totalFrames],
  );

  const showCollabTab = useCallback(
    (tab: "comments" | "diff" | "templates" | "plugins") => {
      setBottomOpen(true);
      setBottomTab(tab);
    },
    [],
  );

  // Keyboard: existing shortcuts plus Wave 4 (palette, markers,
  // in/out, loop, marker jump, shortcuts overlay, delete).
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement;
      const typing = ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName);
      const mod = e.ctrlKey || e.metaKey;
      if (mod && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((open) => !open);
      } else if (mod && e.key.toLowerCase() === "z") {
        e.preventDefault();
        void (e.shiftKey ? redo() : undo());
      } else if (mod && e.key.toLowerCase() === "y") {
        e.preventDefault();
        void redo();
      } else if (mod && e.key.toLowerCase() === "s") {
        e.preventDefault();
        void (e.shiftKey ? saveAs() : save());
      } else if (e.key === "Escape") {
        setPaletteOpen(false);
        setShortcutsOpen(false);
      } else if (!typing && e.key === " ") {
        e.preventDefault();
        setPlaying((p) => !p);
      } else if (!typing && e.key === "ArrowRight") {
        void store.dispatch({ type: "step", delta: e.shiftKey ? 10 : 1, totalFrames });
      } else if (!typing && e.key === "ArrowLeft") {
        void store.dispatch({ type: "step", delta: e.shiftKey ? -10 : -1, totalFrames });
      } else if (!typing && e.key === "?") {
        setShortcutsOpen((open) => !open);
      } else if (!typing && (e.key === "m" || e.key === "M")) {
        addMarkerAtPlayhead();
      } else if (!typing && (e.key === "i" || e.key === "I")) {
        void store.dispatch({ type: "setInPoint", frame: playhead });
        setStatus(`In point ${playhead}f.`);
      } else if (!typing && (e.key === "o" || e.key === "O")) {
        void store.dispatch({ type: "setOutPoint", frame: playhead });
        setStatus(`Out point ${playhead}f.`);
      } else if (!typing && (e.key === "l" || e.key === "L")) {
        toggleLoopRegion();
      } else if (!typing && e.key === "[") {
        jumpMarker(-1);
      } else if (!typing && e.key === "]") {
        jumpMarker(1);
      } else if (!typing && (e.key === "Delete" || e.key === "Backspace")) {
        deleteSelection();
      } else if (!typing && (e.key === "r" || e.key === "R")) {
        toggleReviewMode();
      } else if (!typing && (e.key === "c" || e.key === "C")) {
        showCollabTab("comments");
      } else if (!typing && (e.key === "g" || e.key === "G")) {
        setVpState((prev) => ({ ...prev, gizmoMode: "translate" }));
      } else if (!typing && (e.key === "e" || e.key === "E")) {
        setVpState((prev) => ({ ...prev, gizmoMode: "rotate" }));
      } else if (!typing && (e.key === "s" || e.key === "S")) {
        setVpState((prev) => ({ ...prev, gizmoMode: "scale" }));
      } else if (!typing && (e.key === "v" || e.key === "V")) {
        setBottomOpen(true);
        setBottomTab("viewport");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  // Command palette registry: every major action, one place.
  const commandCtx = {
    open: () => void openProject(),
    save: () => void save(),
    saveAs: () => void saveAs(),
    undo: () => void undo(),
    redo: () => void redo(),
    playPause: () => setPlaying((p) => !p),
    stepForward: () => void store.dispatch({ type: "step", delta: 1, totalFrames }),
    stepBack: () => void store.dispatch({ type: "step", delta: -1, totalFrames }),
    addMarker: addMarkerAtPlayhead,
    addRegion: addRegionFromRange,
    split: splitAtPlayhead,
    duplicate: duplicateSelection,
    deleteSelection,
    exportMp4: () => void exportMp4(),
    validate: () => void validate(),
    togglePanels: () => setBottomOpen((open) => !open),
    toggleLanguage,
    shortcuts: () => setShortcutsOpen(true),
    toggleLoop: toggleLoopRegion,
    prevMarker: () => jumpMarker(-1),
    nextMarker: () => jumpMarker(1),
    importAsset: () => void importAssetPrompt(),
    preview: () => {
      if (tauri) void requestPreview(playhead);
      else setStatus("Demo preview is schematic; Tauri renders the real frame here.");
    },
    addScene,
    showKeyframes: () => {
      setBottomOpen(true);
      setBottomTab("keyframes");
    },
    showAnimation: () => {
      setBottomOpen(true);
      setBottomTab("animation");
    },
    showRig: () => {
      setBottomOpen(true);
      setBottomTab("rig");
    },
    showCharacter: () => {
      setBottomOpen(true);
      setBottomTab("character");
    },
    showSimulation: () => {
      setBottomOpen(true);
      setBottomTab("simulation");
    },
    showViewport: () => {
      setBottomOpen(true);
      setBottomTab("viewport");
    },
    showActivity: () => {
      setBottomOpen(true);
      setBottomTab("activity");
    },
    showMarkers: () => {
      setBottomOpen(true);
      setBottomTab("markers");
    },
    selectLights: () => setSelection({ kind: "lights" }),
    selectLook: () => setSelection({ kind: "look" }),
    showComments: () => showCollabTab("comments"),
    showDiff: () => showCollabTab("diff"),
    showTemplates: () => showCollabTab("templates"),
    showPlugins: () => showCollabTab("plugins"),
    showScript: () => {
      setBottomOpen(true);
      setBottomTab("script");
    },
    showCockpit: () => {
      setBottomOpen(true);
      setBottomTab("cockpit");
    },
    toggleReview: toggleReviewMode,
    reviewReport: () => {
      showCollabTab("comments");
      void showReviewReport();
    },
  };
  type CommandCtx = typeof commandCtx;
  const commands: CommandDef<CommandCtx>[] = [
    { id: "open", title: "Open project", keywords: "load directory", run: (c) => c.open() },
    { id: "save", title: "Save project", shortcut: "Ctrl+S", run: (c) => c.save() },
    { id: "save-as", title: "Save project as (copies assets)", shortcut: "Ctrl+Shift+S", keywords: "copy duplicate project", run: (c) => c.saveAs() },
    { id: "undo", title: "Undo", shortcut: "Ctrl+Z", run: (c) => c.undo() },
    { id: "redo", title: "Redo", shortcut: "Ctrl+Shift+Z", run: (c) => c.redo() },
    { id: "play-pause", title: "Play / pause", shortcut: "Space", run: (c) => c.playPause() },
    { id: "step-forward", title: "Step one frame forward", shortcut: "→", run: (c) => c.stepForward() },
    { id: "step-back", title: "Step one frame back", shortcut: "←", run: (c) => c.stepBack() },
    { id: "add-marker", title: "Add marker at playhead", shortcut: "M", run: (c) => c.addMarker() },
    { id: "add-region", title: "Add region (in/out or playhead)", run: (c) => c.addRegion() },
    { id: "prev-marker", title: "Jump to previous marker", shortcut: "[", run: (c) => c.prevMarker() },
    { id: "next-marker", title: "Jump to next marker", shortcut: "]", run: (c) => c.nextMarker() },
    { id: "toggle-loop", title: "Toggle loop region", shortcut: "L", run: (c) => c.toggleLoop() },
    { id: "split", title: "Split selected clip at playhead", run: (c) => c.split() },
    { id: "duplicate", title: "Duplicate selection", run: (c) => c.duplicate() },
    { id: "delete", title: "Delete selection", shortcut: "Delete", run: (c) => c.deleteSelection() },
    { id: "export", title: "Export MP4", keywords: "render video", run: (c) => c.exportMp4() },
    { id: "validate", title: "Validate project", run: (c) => c.validate() },
    { id: "preview", title: "Render preview frame", run: (c) => c.preview() },
    { id: "import-asset", title: "Import asset (copies into project)", run: (c) => c.importAsset() },
    { id: "add-scene", title: "Add scene", run: (c) => c.addScene() },
    { id: "toggle-panels", title: "Toggle bottom panels", keywords: "keyframes activity markers hide show", run: (c) => c.togglePanels() },
    { id: "show-keyframes", title: "Show keyframe curve panel", run: (c) => c.showKeyframes() },
    { id: "show-animation", title: "Show animation panel", keywords: "animation layers curves state machine shots parameters অ্যানিমেশন", run: (c) => c.showAnimation() },
    { id: "show-rig", title: "Show rig panel", keywords: "rig bones ik skinning weights pose socket রিগ", run: (c) => c.showRig() },
    { id: "show-character", title: "Show character acting panel", keywords: "character acting locomotion blend space facial lip-sync viseme crowd gesture চরিত্র", run: (c) => c.showCharacter() },
    { id: "show-viewport", title: "Show viewport manipulation panel", keywords: "viewport gizmo orbit picking selection bookmark ভিউপোর্ট", run: (c) => c.showViewport() },
    { id: "show-simulation", title: "Show simulation panel", keywords: "simulation physics rigid body cloth hair particles ragdoll destruction debug overlay সিমুলেশন পদার্থ", run: (c) => c.showSimulation() },
    { id: "show-activity", title: "Show session activity log", run: (c) => c.showActivity() },
    { id: "show-markers", title: "Show markers & regions panel", run: (c) => c.showMarkers() },
    { id: "lights", title: "Edit lights", keywords: "directional point spot hemisphere ambient shadow", run: (c) => c.selectLights() },
    { id: "look", title: "Edit look / render settings", keywords: "fog bloom vignette grading tone mapping profile", run: (c) => c.selectLook() },
    { id: "language", title: "Toggle language (English / বাংলা)", run: (c) => c.toggleLanguage() },
    { id: "shortcuts", title: "Keyboard shortcuts help", shortcut: "?", run: (c) => c.shortcuts() },
    { id: "show-comments", title: "Show comments panel", shortcut: "C", keywords: "review feedback মন্তব্য", run: (c) => c.showComments() },
    { id: "toggle-review", title: "Toggle review mode (lock edits)", shortcut: "R", keywords: "review lock read-only", run: (c) => c.toggleReview() },
    { id: "review-report", title: "Review report (markdown)", keywords: "comments export summary", run: (c) => c.reviewReport() },
    { id: "show-diff", title: "Compare with another project (diff)", keywords: "diff changes compare version", run: (c) => c.showDiff() },
    { id: "show-templates", title: "New project from template", keywords: "template create scaffold", run: (c) => c.showTemplates() },
    { id: "show-plugins", title: "Show plugins panel", keywords: "plugin extension run", run: (c) => c.showPlugins() },
    { id: "show-script", title: "Show RMScript panel", keywords: "script rmscript run dry-run স্ক্রিপ্ট", run: (c) => c.showScript() },
    { id: "show-cockpit", title: "Show workflow cockpit", keywords: "cockpit layout theme undo history render queue search health approvals ককপিট", run: (c) => c.showCockpit() },
  ];
  // ---- Wave 17 cockpit wiring ------------------------------------
  const runCommandById = useCallback(
    (id: string) => {
      const command = commands.find((c) => c.id === id);
      if (!command) return;
      setUsage((prev) => recordCommandUse(prev, id, Date.now()));
      command.run(commandCtx);
    },
    // commandCtx/commands are rebuilt each render; id lookup is
    // the stable part.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [commands],
  );

  const cockpitHistory = useMemo(() => historyFromEvents(state.events), [state.events]);
  const jumpHistory = async (index: number) => {
    const plan = jumpPlan(cockpitHistory, index);
    for (let step = 0; step < plan.steps; step += 1) {
      if (plan.direction === "undo") await undo();
      else if (plan.direction === "redo") await redo();
    }
    if (plan.steps > 0) {
      setStatus(
        `History jump: ${plan.steps} ${plan.direction} step(s) (${plan.labels.join(", ")}).`,
      );
    }
  };

  const searchIndex = useMemo(
    () => buildSearchIndex(project, comments),
    [project, comments],
  );
  const pickSearchEntity = (entity: SearchEntity) => {
    setSelectedScene(entity.sceneIndex);
    if (entity.selection) setSelection(entity.selection);
    if (entity.frame !== undefined) setPlayhead(entity.frame);
    setStatus(`Search: ${entity.kind} "${entity.title}" (${entity.detail}).`);
  };

  const batchEntities = useMemo(
    () => [
      ...(viewProject.nodes ?? []).map((node) => ({
        id: node.uid ?? node.name,
        kind: "node",
        locked: node.locked ?? false,
        visible: node.visible ?? true,
      })),
      ...viewProject.objects.map((object) => ({
        id: object.uid ?? object.id,
        kind: "object",
        locked: object.locked ?? false,
        visible: object.visible ?? true,
      })),
      ...viewProject.characters.map((character) => ({
        id: character.uid ?? character.id,
        kind: "character",
        locked: character.locked ?? false,
        visible: character.visible ?? true,
      })),
    ],
    [viewProject],
  );
  const batchSelectedIds = useMemo(() => {
    const ids = [...vpSelectedUids];
    const selectedUid = selectedEntityUid();
    if (selectedUid && !ids.includes(selectedUid)) ids.push(selectedUid);
    return ids;
  }, [vpSelectedUids, selectedEntityUid]);

  const health = useMemo(() => {
    const diagnostics: Diagnostic[] = [];
    for (const message of validation?.errors ?? []) {
      diagnostics.push({ source: "validation", severity: "error", message });
    }
    for (const message of validation?.warnings ?? []) {
      diagnostics.push({ source: "validation", severity: "warning", message });
    }
    for (const asset of assets) {
      if (asset.status === "missing") {
        diagnostics.push({
          source: "asset", severity: "error",
          message: `Missing asset ${asset.path}`, entityId: asset.id,
        });
      } else if (asset.status === "modified") {
        diagnostics.push({
          source: "asset", severity: "warning",
          message: `Modified asset ${asset.path} (sha mismatch)`, entityId: asset.id,
        });
      }
    }
    const unhashed = assets.filter((a) => a.status === "unhashed").length;
    if (unhashed > 0) {
      diagnostics.push({
        source: "asset", severity: "info",
        message: `${unhashed} asset reference(s) unchecked in demo mode.`,
      });
    }
    for (const message of validateSimulation(simulationForProject(viewProject))) {
      diagnostics.push({ source: "simulation", severity: "warning", message });
    }
    const rigCount = viewProject.rigs?.length ?? 0;
    if (rigCount > 0) {
      diagnostics.push({
        source: "rig", severity: "info",
        message: `${rigCount} rig(s) in selected scene; see Rig tab for bone detail.`,
      });
    }
    return aggregateHealth(diagnostics);
  }, [validation, assets, viewProject]);

  const structuredErrors = useMemo(
    () => state.errors.map((e) => makeStructuredError(e.code, e.message, e.at)),
    [state.errors],
  );
  const agentEvents: AgentEvent[] = useMemo(
    () =>
      state.events.map((event) => ({
        id: `event-${event.seq}`,
        at: event.at,
        actor: "editor",
        kind: event.kind,
        summary: event.summary,
      })),
    [state.events],
  );

  const applyLayoutPresetAndTab = (preset: LayoutPresetName) => {
    const next = applyLayoutPreset(preset);
    setLayout(next);
    setBottomOpen(true);
    setBottomTab(next.bottomTab as typeof bottomTab);
    setStatus(`Layout preset ${preset} (bottom tab ${next.bottomTab}).`);
  };

  const resetCockpitWorkspace = () => {
    const prefs = resetWorkspace();
    setUsage(prefs.usage);
    setLayout(prefs.layout);
    setAppearance(prefs.appearance);
    setBindings(prefs.bindings);
    setBottomTab("cockpit");
    setStatus("Workspace reset: layout, theme, recents/favorites and shortcuts back to defaults.");
  };

  const rebindCommand = (commandId: string, binding: string): string => {
    if (!binding.trim()) return "Type a binding like Ctrl+Shift+P first.";
    const result = rebindShortcut(bindings, commandId, binding);
    if (!result.ok) {
      return result.reason === "conflict"
        ? `Conflict: ${binding} already bound to ${result.conflictWith}.`
        : `Invalid binding "${binding}".`;
    }
    setBindings(result.bindings);
    return `Bound ${commandId} to ${result.bindings[commandId]} (cheat sheet updated; core keys still follow the built-in map).`;
  };

  const requestDeleteApproval = () => {
    const summary = `Delete current selection (${selection?.kind ?? "none"})`;
    setApprovals((queue) =>
      requestApproval(
        queue,
        {
          id: `approval-delete-${Date.now()}`,
          action: "delete-selection",
          summary,
          destructive: true,
        },
        Date.now(),
      ),
    );
    setStatus("Approval requested in the cockpit — approve there to delete, reject to keep.");
  };

  const decideCockpitApproval = (id: string, decision: "approved" | "rejected") => {
    const { queue, decided } = decideApproval(approvals, id, decision, Date.now());
    setApprovals(queue);
    if (!decided) {
      setStatus("Approval already decided or expired — nothing done.");
      return;
    }
    void store.dispatch({
      type: "log",
      kind: "info",
      summary: `Approval ${decision}: ${decided.summary}`,
    });
    if (decision === "approved" && decided.action === "delete-selection") {
      deleteSelection();
      setStatus(`Approved and executed: ${decided.summary}.`);
    } else {
      setStatus(`Approval ${decision}: ${decided.summary}.`);
    }
  };

  const renderAction = (id: string, action: RenderAction) => {
    setRenderQueue((queue) => transitionRenderJob(queue, id, action));
    if (action.type === "retry") {
      // Retry re-runs the export for the same job (demo re-blocks
      // honestly instead of pretending to render).
      void runExportJob(id);
    }
  };

  const copyDiagnostics = () => {
    const text = diagnosticsText(structuredErrors, {
      project: project.name,
      mode: tauri ? "tauri" : "demo",
      frame: String(playhead),
      scene: `${sceneIndex + 1}/${count}`,
    });
    if (navigator.clipboard?.writeText) {
      void navigator.clipboard
        .writeText(text)
        .then(() => setStatus("Diagnostics copied to clipboard."))
        .catch(() => setStatus(`Copy failed. Diagnostics: ${text.split("\n")[0]}…`));
    } else {
      setStatus("Clipboard unavailable in this browser context.");
    }
  };

  const openContextMenu = (e: { clientX: number; clientY: number }) => {
    setContextMenu({
      x: e.clientX,
      y: e.clientY,
      items: [
        { id: "duplicate", label: "Duplicate selection", run: duplicateSelection },
        { id: "split", label: "Split at playhead", run: splitAtPlayhead },
        {
          id: "delete",
          label: "Delete selection (asks approval)",
          danger: true,
          run: () => {
            setBottomOpen(true);
            setBottomTab("cockpit");
            requestDeleteApproval();
          },
        },
        {
          id: "cockpit",
          label: "Show workflow cockpit",
          run: () => {
            setBottomOpen(true);
            setBottomTab("cockpit");
          },
        },
        { id: "palette", label: "Command palette", shortcut: "Ctrl+K", run: () => setPaletteOpen(true) },
        { id: "shortcuts", label: "Keyboard shortcuts", shortcut: "?", run: () => setShortcutsOpen(true) },
      ],
    });
  };

  // Palette order for an empty query: favorites, recents, context
  // suggestions, then registry order (rankCommands). Running a
  // command records it as a recent.
  const suggestionIds = contextSuggestions(selection?.kind ?? null, bottomTab);
  const paletteItems: PaletteItem[] = [
    ...rankCommands(commands, usage, {
      selectionKind: selection?.kind ?? null,
      tab: bottomTab,
    }).map((command) => ({
      id: command.id,
      title: command.title,
      keywords: command.keywords,
      shortcut: bindings[command.id] ?? command.shortcut,
      favorite: usage.favorites.includes(command.id),
      badge: usage.favorites.includes(command.id)
        ? "favorite"
        : usage.recents.some((r) => r.id === command.id)
          ? "recent"
          : suggestionIds.includes(command.id)
            ? "suggested"
            : undefined,
      run: () => runCommandById(command.id),
    })),
    ...markers.map((marker, index) => ({
      id: `jump-marker-${index}`,
      title: `Jump to marker "${marker.name}" (frame ${marker.frame})`,
      keywords: "marker goto",
      run: () => setPlayhead(marker.frame),
    })),
    ...comments
      .filter((comment) => comment.frame !== null && comment.frame !== undefined)
      .map((comment) => ({
        id: `jump-comment-${comment.id}`,
        title: `Jump to comment by ${comment.author} (frame ${comment.frame})`,
        keywords: "comment review goto",
        run: () => {
          showCollabTab("comments");
          setPlayhead(comment.frame ?? 0);
        },
      })),
  ];

  const autosaveLabel = !dirty
    ? t("saved")
    : state.lastAutosaveAt !== null &&
        state.lastEditAt !== null &&
        state.lastAutosaveAt >= state.lastEditAt
      ? `${t("autosaved")} ${new Date(state.lastAutosaveAt).toLocaleTimeString()}`
      : t("unsaved");

  const openComments = openCommentCount(comments);

  return (
    <div
      className={reviewMode ? "app review-mode" : "app"}
      data-theme={appearance.theme}
      data-reduced-motion={appearance.reducedMotion ? "true" : "false"}
      dir={directionFor(appearance)}
      style={{
        ...(themeCssVars(appearance) as CSSProperties),
        fontSize: `${13 * appearance.fontScale}px`,
      }}
      onDragOver={(e) => e.preventDefault()}
      onDrop={(e) => void onWindowDrop(e)}
    >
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
        <span
          className={dirty ? "autosave-state unsaved" : "autosave-state saved"}
          aria-label={`Save state: ${autosaveLabel}`}
        >
          {autosaveLabel}
        </span>
        <input
          className="path-input"
          value={pathInput}
          onChange={(e) => setPathInput(e.target.value)}
          aria-label="Project path"
        />
        <button onClick={() => void openProject()} aria-label={t("open")} data-testid={TEST_IDS.toolbarOpen}>{t("open")}</button>
        <select
          className="recent-select"
          aria-label={t("recent")}
          value=""
          onChange={(e) => {
            const path = e.target.value;
            if (!path) return;
            if (!tauri) {
              setStatus("Demo mode: recent projects need the Tauri app.");
              return;
            }
            setPathInput(path);
            void bridge
              .openProject(path)
              .then((session) => {
                adoptState(session, `Opened ${path}`);
                setSelectedScene(0);
                setStatus(`Opened ${path}.`);
              })
              .catch((err: unknown) => fail(err, "E_OPEN"));
          }}
        >
          <option value="">{t("recent")}…</option>
          {tauri ? (
            recent.map((r) => (
              <option key={r.path} value={r.path} disabled={!r.exists}>
                {r.name}
                {r.exists ? "" : " (missing)"}
              </option>
            ))
          ) : (
            <option value="projects/examples/fox-dialogue">fox-dialogue (demo)</option>
          )}
        </select>
        <button onClick={() => void newProject()} disabled={reviewMode} aria-label={t("new")}>{t("new")}</button>
        <button onClick={() => void save()} disabled={reviewMode} aria-label={t("save")} data-testid={TEST_IDS.toolbarSave}>{t("save")}</button>
        <button
          onClick={() => void saveAs()}
          disabled={reviewMode}
          aria-label={t("saveAs")}
          title="Save as a new project directory (assets are copied)"
        >
          {t("saveAs")}
        </button>
        <button onClick={() => void undo()} disabled={!canUndo || reviewMode} aria-label={t("undo")}>
          {t("undo")}
        </button>
        <button onClick={() => void redo()} disabled={!canRedo || reviewMode} aria-label={t("redo")}>
          {t("redo")}
        </button>
        <button
          onClick={toggleReviewMode}
          className={reviewMode ? "review-toggle active" : "review-toggle"}
          aria-pressed={reviewMode}
          aria-label={`${t("reviewMode")} (R)`}
          title={`${t("reviewMode")} (R) — ${t("comments")}: ${openComments} ${t("openComments")}`}
        >
          {t("reviewMode")}
          {openComments > 0 && <span className="comment-badge">{openComments}</span>}
        </button>
        <button onClick={() => void validate()} aria-label={t("validate")}>{t("validate")}</button>
        <button
          aria-label={t("previewFrame")}
          onClick={() => {
            if (tauri) void requestPreview(playhead);
            else setStatus("Demo preview is schematic; Tauri renders the real frame here.");
          }}
        >
          {t("previewFrame")}
        </button>
        <button
          onClick={() => setPaletteOpen(true)}
          data-testid={TEST_IDS.toolbarPalette}
          aria-label={`${t("palette")} (Ctrl+K)`}
          title="Command palette (Ctrl/Cmd+K)"
        >
          {t("palette")} ⌘K
        </button>
        <button
          onClick={toggleLanguage}
          aria-label="Toggle language English / Bangla"
          title="Language / ভাষা"
        >
          {t("language")}
        </button>
        <button
          onClick={() => setShortcutsOpen(true)}
          aria-label={t("shortcuts")}
          title={t("shortcuts")}
        >
          ?
        </button>
        <span className={tauri ? "badge live" : "badge demo"}>{tauri ? "TAURI" : "DEMO MODE"}</span>
      </header>

      {reviewMode && (
        <div className="review-banner" role="status">
          <span>{t("reviewLocked")}</span>
          <button
            className="mini"
            aria-label={`${t("comments")} (${openComments} ${t("openComments")})`}
            onClick={() => showCollabTab("comments")}
          >
            {t("comments")} ({openComments})
          </button>
          <button className="mini" aria-label={`${t("reviewMode")} off`} onClick={toggleReviewMode}>
            {t("reviewMode")} ✕
          </button>
        </div>
      )}

      {state.recovery && (
        <div className="recovery-banner" role="alert">
          <span>
            {t("recovery")} ({state.recovery.project_name} ·{" "}
            {new Date(state.recovery.saved_at_unix * 1000).toLocaleString()})
          </span>
          <button
            aria-label={t("restore")}
            onClick={() =>
              void bridge
                .restoreRecovery()
                .then((session) => {
                  adoptState(session, "Restored autosave");
                  setStatus("Restored autosaved project.");
                })
                .catch((err: unknown) => fail(err, "E_RECOVERY"))
            }
          >
            {t("restore")}
          </button>
          <button
            aria-label={t("discard")}
            onClick={() =>
              void bridge
                .discardRecovery()
                .then((session) => {
                  adoptState(session, "Discarded autosave");
                  setStatus("Discarded autosave.");
                })
                .catch((err: unknown) => fail(err, "E_RECOVERY"))
            }
          >
            {t("discard")}
          </button>
        </div>
      )}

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
            t={t}
          />
          <div
            onContextMenu={(e) => {
              e.preventDefault();
              openContextMenu(e);
            }}
          >
          <Hierarchy
            project={viewProject}
            sceneName={sceneRows[sceneIndex]?.name ?? "Scene 1"}
            groups={project.scenes?.[sceneIndex]?.groups ?? []}
            selection={selection}
            onSelect={setSelection}
            apply={applyInScene}
            t={t}
          />
          </div>
          <AssetBrowser
            assets={assets}
            tauri={tauri}
            t={t}
            onImport={() => void importAssetPrompt()}
            onRelink={(asset) => void relinkAssetPrompt(asset)}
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
        </aside>
        <div
          className="divider vertical"
          onPointerDown={(e) => {
            const start = leftWidth;
            startPanelDrag(e, (dx) => setLeftWidth(Math.max(190, Math.min(440, start + dx))));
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
            previewStale={previewImg !== null && previewRevision < state.revision}
            adapterName={adapterName}
            tauri={tauri}
            profile={profile}
            onProfile={(p) => {
              setProfile(p);
              if (tauri) void requestPreview(playhead, p);
            }}
            guides={guides}
            onGuides={setGuides}
            vpZoom={vpZoom}
            vpPan={vpPan}
            onVpZoom={setVpZoom}
            onVpPan={setVpPan}
            fpsStats={fpsStats}
            t={t}
            onTogglePlay={() => setPlaying((p) => !p)}
            onStep={(delta) =>
              void store.dispatch({ type: "step", delta, totalFrames })
            }
            vpState={vpState}
            vpSelectedUids={vpSelectedUids}
            vpVisibility={vpVisibility}
            onVpPick={(uid, additive) => {
              if (!uid) return;
              setVpSelectedUids((prev) =>
                additive
                  ? prev.includes(uid)
                    ? prev.filter((u) => u !== uid)
                    : [...prev, uid]
                  : [uid],
              );
              void store.dispatch({ type: "select", selection: { kind: "node", uid } });
            }}
          />
          <section className="exportbar">
            <label>
              {t("exportMp4")}
              <input
                value={exportOutput}
                aria-label="Export output path"
                onChange={(e) => setExportOutput(e.target.value)}
              />
            </label>
            <select
              value={exportQuality}
              aria-label="Export quality"
              onChange={(e) => setExportQuality(e.target.value)}
            >
              <option value="draft">draft</option>
              <option value="standard">standard</option>
              <option value="high">high</option>
            </select>
            <button onClick={() => void exportMp4()} aria-label={t("exportMp4")} data-testid={TEST_IDS.toolbarExport}>
              {tauri ? "Export" : "Export (Tauri only)"}
            </button>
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
            transition={transitionAfter(project, sceneIndex)}
          />
        </aside>
      </div>

      <div
        className="divider horizontal"
        onPointerDown={(e) => {
          const start = bottomHeight;
          startPanelDrag(e, (_dx, dy) =>
            setBottomHeight(Math.max(180, Math.min(560, start - dy))),
          );
        }}
      />
      <section className="bottom" style={{ height: bottomOpen ? bottomHeight : 34 }}>
        <div
          className="timeline-column"
          onContextMenu={(e) => {
            e.preventDefault();
            openContextMenu(e);
          }}
        >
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
            markers={markers}
            regions={regions}
            inPoint={state.inPoint}
            outPoint={state.outPoint}
            loopRegion={state.loopRegion}
            onDropAsset={dropAssetOnTimeline}
            t={t}
          />
        </div>
        <div className="bottom-panel">
          <div className="bottom-tabs" role="tablist" aria-label="Bottom panels">
            {(
              [
                ["assets", t("assets")],
                ["cockpit", t("cockpit")],
                ["viewport", t("viewport")],
                ["comments", t("comments")],
                ["character", t("characterActing")],
                ["simulation", t("simulation")],
                ["rig", t("rig")],
                ["animation", t("animation")],
                ["keyframes", t("keyframes")],
                ["markers", t("markers")],
                ["diff", t("diff")],
                ["templates", t("templates")],
                ["plugins", t("plugins")],
                ["script", t("script")],
                ["web", t("web")],
                ["finishing", t("finishing")],
                ["packs", "Packs"],
                ["activity", t("activity")],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                role="tab"
                data-testid={`bottom-tab-${id}`}
                aria-selected={bottomOpen && bottomTab === id}
                aria-label={
                  id === "comments"
                    ? `${label} (${openComments} ${t("openComments")})`
                    : label
                }
                className={bottomOpen && bottomTab === id ? "tab active" : "tab"}
                onClick={() => {
                  setBottomTab(id);
                  setBottomOpen(true);
                }}
              >
                {label}
                {id === "comments" && openComments > 0 && (
                  <span className="comment-badge" aria-hidden="true">
                    {openComments}
                  </span>
                )}
              </button>
            ))}
            <button
              className="mini tab-collapse"
              aria-label={bottomOpen ? "Collapse bottom panel" : "Expand bottom panel"}
              onClick={() => setBottomOpen((open) => !open)}
            >
              {bottomOpen ? "▾" : "▴"}
            </button>
          </div>
          {bottomOpen && bottomTab === "assets" && (
            <ImportWizardPanel
              lang={lang}
              onImport={(plan) =>
                setStatus(
                  `Import plan ready: ${plan.entries.length} file(s) staged — execute via asset_import (session/CLI) or the Tauri import flow.`,
                )
              }
            />
          )}
          {bottomOpen && bottomTab === "web" && (
            <WebPanel lang={lang} projectName={state.project.name} />
          )}
          {bottomOpen && bottomTab === "finishing" && (
            <FinishingPanel lang={lang} projectName={state.project.name} />
          )}
          {bottomOpen && bottomTab === "cockpit" && (
            <CockpitPanel
              t={t}
              demo={!tauri}
              layout={layout}
              onLayoutPreset={applyLayoutPresetAndTab}
              onLayoutChange={setLayout}
              appearance={appearance}
              onAppearance={setAppearance}
              usage={usage}
              commands={commands}
              suggestions={suggestionIds
                .map((id) => commands.find((c) => c.id === id))
                .filter((c): c is (typeof commands)[number] => c !== undefined)}
              onRunCommand={runCommandById}
              onToggleFavorite={(id) => setUsage((prev) => toggleFavorite(prev, id))}
              history={cockpitHistory}
              onJumpHistory={(index) => void jumpHistory(index)}
              renderQueue={renderQueue}
              onRenderAction={renderAction}
              onEnqueueExport={() => void exportMp4()}
              agentEvents={agentEvents}
              approvals={approvals}
              onRequestApproval={requestDeleteApproval}
              onDecideApproval={decideCockpitApproval}
              searchIndex={searchIndex}
              onSearchPick={pickSearchEntity}
              batchEntities={batchEntities}
              batchSelectedIds={batchSelectedIds}
              health={health}
              errors={structuredErrors}
              onCopyDiagnostics={copyDiagnostics}
              bindings={bindings}
              onRebind={rebindCommand}
              onResetWorkspace={resetCockpitWorkspace}
              onPluginAction={(label) => {
                void store.dispatch({
                  type: "log",
                  kind: "info",
                  summary: `Declarative plugin action "${label}" (example panel; no code executed)`,
                });
                setStatus(
                  `Plugin action "${label}": declarative example only — no plugin code runs in the editor.`,
                );
              }}
              onContextMenu={openContextMenu}
            />
          )}
          {bottomOpen && bottomTab === "viewport" && (
            <ViewportPanel
              project={viewProject}
              playhead={playhead}
              state={vpState}
              onState={setVpState}
              selectedUids={vpSelectedUids}
              onSelectUids={(uids) => {
                setVpSelectedUids(uids);
                if (uids[0]) {
                  void store.dispatch({
                    type: "select",
                    selection: { kind: "node", uid: uids[0] },
                  });
                }
              }}
              visibility={
                Object.keys(vpVisibility).length
                  ? vpVisibility
                  : defaultVisibility(vpNodes(viewProject).map((n) => n.uid))
              }
              onVisibility={setVpVisibility}
              apply={applyInScene}
              t={t}
            />
          )}
          {bottomOpen && bottomTab === "character" && (
            <CharacterPanel
              project={viewProject}
              playheadLocal={atPlayhead.localFrame}
              sceneIndex={sceneIndex}
              selection={selection}
              t={t}
            />
          )}
          {bottomOpen && bottomTab === "simulation" && (
            <SimulationPanel
              project={viewProject}
              playheadLocal={atPlayhead.localFrame}
              sceneIndex={sceneIndex}
              onEdit={(edit) => void applyInScene(edit)}
              t={t}
            />
          )}
          {bottomOpen && bottomTab === "rig" && (
            <RigPanel
              project={viewProject}
              playheadLocal={atPlayhead.localFrame}
              t={t}
            />
          )}
          {bottomOpen && bottomTab === "animation" && (
            <AnimationPanel
              project={viewProject}
              fps={project.fps}
              playheadLocal={atPlayhead.localFrame}
              sceneDurationFrames={viewProject.duration_frames}
              t={t}
            />
          )}
          {bottomOpen && bottomTab === "keyframes" && (
            <KeyframePanel
              project={viewProject}
              fps={project.fps}
              sceneDurationFrames={viewProject.duration_frames}
              playheadLocal={atPlayhead.localFrame}
              apply={applyInScene}
              onStatus={setStatus}
              t={t}
            />
          )}
          {bottomOpen && bottomTab === "markers" && (
            <MarkersPanel
              markers={markers}
              regions={regions}
              playhead={playhead}
              loopRegion={state.loopRegion}
              inPoint={state.inPoint}
              outPoint={state.outPoint}
              apply={apply}
              onJump={setPlayhead}
              onAddMarker={addMarkerAtPlayhead}
              onAddRegion={addRegionFromRange}
              onSetLoop={(region) =>
                void store.dispatch({ type: "setLoopRegion", region })
              }
              t={t}
            />
          )}
          {bottomOpen && bottomTab === "activity" && (
            <EventLogPanel events={state.events} />
          )}
          {bottomOpen && bottomTab === "comments" && (
            <CommentsPanel
              comments={comments}
              fps={project.fps}
              playhead={playhead}
              totalFrames={totalFrames}
              author={author}
              demo={!tauri}
              reviewMode={reviewMode}
              report={reviewReport}
              t={t}
              onAuthorChange={changeAuthor}
              onJump={setPlayhead}
              onAdd={(body) => void addComment(body)}
              onReply={(id, body) => void replyComment(id, body)}
              onResolve={(id, resolved) => void resolveComment(id, resolved)}
              onToggleReviewMode={toggleReviewMode}
              onReviewReport={() => void showReviewReport()}
            />
          )}
          {bottomOpen && bottomTab === "diff" && (
            <DiffPanel demo={!tauri} t={t} onRun={runDiff} />
          )}
          {bottomOpen && bottomTab === "templates" && (
            <TemplatesPanel
              templates={templates}
              demo={!tauri}
              t={t}
              onInstantiate={instantiateTemplate}
            />
          )}
          {bottomOpen && bottomTab === "plugins" && (
            <PluginsPanel
              plugins={plugins}
              demo={!tauri}
              t={t}
              onRun={runPlugin}
            />
          )}
          {bottomOpen && bottomTab === "script" && (
            <ScriptPanel
              demo={!tauri}
              reviewMode={reviewMode}
              t={t}
              onRun={runScript}
            />
          )}
          {bottomOpen && bottomTab === "packs" && (
            <div
              className="pack-panels"
              data-testid="pack-panels"
              style={{ overflowY: "auto", maxHeight: "100%" }}
            >
              <AgentPanel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
              <PipelinePanel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
              <PerfPanel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
              <SecurityPanel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
              <PluginPanel
                lang={lang}
                plugins={plugins}
                onDispatch={tauri ? packDispatch : undefined}
              />
              <TrustPanel
                lang={lang}
                comments={comments.map((c) => ({
                  id: c.id,
                  author: c.author,
                  text: c.body,
                  atMs: Date.parse(c.createdAt) || 0,
                  frame: c.frame ?? undefined,
                  resolved: c.resolvedBy != null,
                  replies: c.replies.map((r, i) => ({
                    id: `${c.id}-reply-${i}`,
                    author: r.author,
                    text: r.body,
                    atMs: Date.parse(r.createdAt) || 0,
                  })),
                }))}
                onDispatch={tauri ? packDispatch : undefined}
              />
              <ProofPanel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
              <ProductionPanel
                lang={lang}
                projectName={state.project.name}
                onDispatch={tauri ? packDispatch : undefined}
              />
              <PackScriptPanel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
              <RenderPanel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
              <PackRigPanel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
              <WebRuntimePanel
                lang={lang}
                projectName={state.project.name}
                onDispatch={tauri ? packDispatch : undefined}
              />
              <EfSurfacePanel lang={lang} tauri={tauri} />
              <Wave8Panel lang={lang} onDispatch={tauri ? packDispatch : undefined} />
            </div>
          )}
        </div>
      </section>
      <footer className="statusbar">
        <span>{status}</span>
        <span className="muted">
          frame {playhead} · {frameToTimecode(playhead, project.fps)} · scene{" "}
          {atPlayhead.sceneIndex + 1}/{count} {sceneRows[atPlayhead.sceneIndex]?.name} ·
          local {atPlayhead.localFrame}
          {state.loopRegion
            ? ` · loop ${state.loopRegion.label} ${state.loopRegion.start}..${state.loopRegion.end}`
            : ""}
          {atPlayhead.transition
            ? ` · ${atPlayhead.transition.kind} ${Math.round(atPlayhead.transition.progress * 100)}%`
            : ""}
          {validation ? (validation.valid ? " · valid" : " · INVALID") : ""}
        </span>
      </footer>
      <ErrorPanel
        errors={state.errors}
        onDismiss={(seq) => void store.dispatch({ type: "dismissError", seq })}
      />
      {paletteOpen && (
        <CommandPalette
          items={paletteItems}
          placeholder={t("palettePlaceholder")}
          onClose={() => setPaletteOpen(false)}
          onToggleFavorite={(id) => setUsage((prev) => toggleFavorite(prev, id))}
        />
      )}
      {shortcutsOpen && (
        <ShortcutsOverlay t={t} onClose={() => setShortcutsOpen(false)} />
      )}
      {contextMenu && (
        <ContextMenu
          x={contextMenu.x}
          y={contextMenu.y}
          items={contextMenu.items}
          onClose={() => setContextMenu(null)}
        />
      )}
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
  t: Translate;
}) {
  return (
    <section className="panel scene-panel">
      <h3>
        {props.t("scenes")}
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
  apply: (edit: Edit) => Promise<void>;
  t: Translate;
}) {
  const { project, selection, onSelect, apply } = props;
  const [tagFilter, setTagFilter] = useState("");
  const nodeRows = useMemo(
    () => filterNodeTreeByTag(flattenNodeTree(project.nodes ?? []), tagFilter),
    [project.nodes, tagFilter],
  );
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
  return (
    <>
      <section className="panel">
        <h3>{props.t("hierarchy")}</h3>
        <p className="muted hierarchy-scene">{props.sceneName}</p>
        <h4>
          Scene graph{" "}
          <span className="muted">
            {(project.nodes ?? []).length} nodes · {(project.prefabs ?? []).length} prefabs
          </span>
        </h4>
        <label className="node-filter">
          <span className="muted">tag filter</span>
          <input
            type="search"
            value={tagFilter}
            placeholder="hero, glow, mesh…"
            aria-label="Filter scene graph by tag, name or kind"
            onChange={(e) => setTagFilter(e.target.value)}
          />
        </label>
        {(project.nodes ?? []).length === 0 ? (
          <p className="muted node-empty">No scene-graph nodes in this scene.</p>
        ) : nodeRows.length === 0 ? (
          <p className="muted node-empty">No nodes match “{tagFilter}”.</p>
        ) : (
          <ul className="plain node-tree">
            {nodeRows.map(({ node, depth }) => {
              const uid = node.uid || node.name;
              const selected =
                selection?.kind === "node" && selection.uid === uid;
              return (
                <li
                  key={uid}
                  className={selected ? "node-row selected" : "node-row"}
                  style={{ paddingLeft: `${depth * 14}px` }}
                >
                  <button
                    className="node-main"
                    onClick={() => onSelect({ kind: "node", uid })}
                    title={`${node.name} · ${nodeKindLabel(node.kind)}${node.tags.length ? ` · ${node.tags.join(", ")}` : ""}`}
                  >
                    <span className="node-kind">{nodeKindLabel(node.kind)}</span>
                    <span className="node-name">{node.name}</span>
                    {!node.visible && <span className="muted">hidden</span>}
                    {!node.render_enabled && <span className="muted">no-render</span>}
                    {node.locked && <span className="muted">locked</span>}
                  </button>
                  <span className="node-toggles">
                    <button
                      className="mini node-toggle"
                      aria-label={`${node.visible ? "Hide" : "Show"} node ${node.name}`}
                      title={node.visible ? "Hide node" : "Show node"}
                      onClick={() =>
                        void apply({
                          type: "setNodeFlags",
                          uid,
                          visible: !node.visible,
                        })
                      }
                    >
                      {node.visible ? "hide" : "show"}
                    </button>
                    <button
                      className="mini node-toggle"
                      aria-label={`${node.locked ? "Unlock" : "Lock"} node ${node.name}`}
                      title={node.locked ? "Unlock node" : "Lock node"}
                      onClick={() =>
                        void apply({
                          type: "setNodeFlags",
                          uid,
                          locked: !node.locked,
                        })
                      }
                    >
                      {node.locked ? "unlock" : "lock"}
                    </button>
                  </span>
                </li>
              );
            })}
          </ul>
        )}
        {(project.active_layers ?? []).length > 0 && (
          <p className="muted node-active-layers">
            active layers: {(project.active_layers ?? []).join(", ")}
          </p>
        )}
        <h4>{props.t("objects")}</h4>
        <ul className="plain">
          {project.objects.map((o) =>
            item(
              o.id,
              { kind: "object", id: o.id },
              `${o.kind}${o.visible === false ? " · hidden" : ""}${o.locked ? " · locked" : ""}`,
            ),
          )}
        </ul>
        <h4>{props.t("characters")}</h4>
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
        <h4>{props.t("layers")}</h4>
        <ul className="plain">
          {project.layers.map((l, index) => item(l.id, { kind: "layer", index }))}
        </ul>
        <ul className="plain">
          {item(props.t("camera"), { kind: "camera" }, project.camera_track ? "track" : "static")}
          {item(props.t("lights"), { kind: "lights" }, `${(project.lights.point?.length ?? 0)} point · ${(project.lights.spot?.length ?? 0)} spot`)}
          {item(props.t("look"), { kind: "look" }, normalizeLook(project.look).render_profile.toLowerCase())}
          {item(props.t("subtitleStyle"), { kind: "subtitleStyle" })}
          {item(props.t("projectSettings"), { kind: "project" })}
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
  previewStale: boolean;
  adapterName: string;
  tauri: boolean;
  profile: RenderProfile;
  onProfile: (p: RenderProfile) => void;
  guides: boolean;
  onGuides: (g: boolean) => void;
  vpZoom: number;
  vpPan: { x: number; y: number };
  onVpZoom: (z: number) => void;
  onVpPan: (p: { x: number; y: number }) => void;
  fpsStats: FpsStats;
  t: Translate;
  onTogglePlay: () => void;
  onStep: (delta: number) => void;
  vpState: ViewportState;
  vpSelectedUids: string[];
  vpVisibility: VisibilityMap;
  onVpPick: (uid: string | null, additive: boolean) => void;
}) {
  const { project, playhead, t } = props;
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

  const startPan = (e: ReactPointerEvent) => {
    if (props.vpZoom <= 1) return;
    const startX = e.clientX;
    const startY = e.clientY;
    const origin = props.vpPan;
    const move = (ev: PointerEvent) =>
      props.onVpPan({ x: origin.x + ev.clientX - startX, y: origin.y + ev.clientY - startY });
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  return (
    <section className="viewport-wrap">
      <div className="viewport-tools">
        <label>
          {t("profile")}
          <select
            value={props.profile}
            aria-label="Preview render profile"
            onChange={(e) => props.onProfile(e.target.value as RenderProfile)}
          >
            <option value="Preview">Preview</option>
            <option value="Standard">Standard</option>
            <option value="Film">Film</option>
          </select>
        </label>
        <label>
          <input
            type="checkbox"
            checked={props.guides}
            aria-label={t("guides")}
            onChange={(e) => props.onGuides(e.target.checked)}
          />{" "}
          {t("guides")}
        </label>
        <span className="vp-zoom-controls">
          <button
            className="mini"
            aria-label="Zoom preview out"
            onClick={() => props.onVpZoom(Math.max(0.5, props.vpZoom / 1.25))}
          >
            −
          </button>
          <span aria-label="Preview zoom">{Math.round(props.vpZoom * 100)}%</span>
          <button
            className="mini"
            aria-label="Zoom preview in"
            onClick={() => props.onVpZoom(Math.min(4, props.vpZoom * 1.25))}
          >
            +
          </button>
          <button
            className="mini"
            aria-label="Reset preview zoom and pan"
            onClick={() => {
              props.onVpZoom(1);
              props.onVpPan({ x: 0, y: 0 });
            }}
          >
            reset
          </button>
        </span>
        {props.previewStale && (
          <span className="stale-badge" role="status">
            {t("stale")}
          </span>
        )}
        <span className="muted fps-meter" aria-label="Playback frame rate">
          {props.playing || props.fpsStats.frames > 0
            ? `${props.fpsStats.fps.toFixed(0)} fps · dropped ${props.fpsStats.dropped}`
            : ""}
        </span>
      </div>
      <div
        className="viewport"
        onWheel={(e) => {
          if (e.ctrlKey || e.metaKey) {
            e.preventDefault();
            props.onVpZoom(
              Math.max(0.5, Math.min(4, props.vpZoom * (e.deltaY < 0 ? 1.1 : 0.9))),
            );
          }
        }}
        onPointerDown={startPan}
        onClick={(e) => {
          if (props.vpZoom > 1) return;
          const rect = e.currentTarget.getBoundingClientRect();
          const ndc = pointerToNdc(
            e.clientX,
            e.clientY,
            { left: rect.left, top: rect.top, width: rect.width, height: rect.height },
            window.devicePixelRatio || 1,
          );
          const uid = clickSelect(
            vpNodes(project),
            props.vpState.camera,
            VP_ASPECT,
            ndc,
            0.35,
          );
          props.onVpPick(uid, e.shiftKey);
        }}
      >
        <div
          className="vp-stage"
          style={{
            transform: `translate(${props.vpPan.x}px, ${props.vpPan.y}px) scale(${props.vpZoom})`,
          }}
        >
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
          <ViewportOverlay
            project={project}
            state={props.vpState}
            selectedUids={props.vpSelectedUids}
            visibility={props.vpVisibility}
            agentUids={[]}
            fps={props.fpsStats.fps}
            dropped={props.fpsStats.dropped}
          />
          {props.guides && (
            <div className="safe-guides" aria-hidden="true">
              <div className="safe-action">
                <span>action safe</span>
              </div>
              <div className="safe-title">
                <span>title safe</span>
              </div>
              <div className="safe-cross-h" />
              <div className="safe-cross-v" />
            </div>
          )}
        </div>
        <div className="vp-frame">
          frame {props.globalFrame} / {props.totalFrames - 1} · local {playhead} ·{" "}
          {frameToTimecode(props.globalFrame, project.fps)}
          {props.adapterName ? ` · ${props.adapterName}` : ""}
        </div>
      </div>
      <div className="transport">
        <button onClick={() => props.onStep(-10)} aria-label="Back 10 frames">|◀◀</button>
        <button onClick={() => props.onStep(-1)} aria-label="Previous frame">◀</button>
        <button className="play" onClick={props.onTogglePlay} aria-label={props.playing ? t("pause") : t("play")}>
          {props.playing ? t("pause") : t("play")}
        </button>
        <button onClick={() => props.onStep(1)} aria-label="Next frame">▶</button>
        <button onClick={() => props.onStep(10)} aria-label="Forward 10 frames">▶▶|</button>
        <span className="muted">space · ←/→ · M marker · I/O · L loop · Ctrl+K</span>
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
  /** Sequence transition after this scene, if any. */
  transition?: { kind: string; duration_frames: number; direction: string };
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
        {props.sceneIndex < props.sceneCount - 1 && (
          <>
            <h4>Transition to next scene</h4>
            <label className="field">
              <span>kind</span>
              <select
                value={props.transition?.kind ?? "None"}
                aria-label="Sequence transition kind"
                onChange={(e) =>
                  void apply({
                    type: "setSequenceTransition",
                    after_scene: props.sceneIndex,
                    kind: e.target.value === "None" ? null : e.target.value,
                    duration_frames: props.transition?.duration_frames ?? 15,
                    direction: props.transition?.direction ?? "Left",
                  })
                }
              >
                <option>None</option>
                <option>Fade</option>
                <option>Dissolve</option>
                <option>Slide</option>
                <option>Wipe</option>
                <option>Zoom</option>
              </select>
            </label>
            {props.transition && (
              <>
                <NumField
                  label="overlap frames"
                  value={props.transition.duration_frames}
                  onCommit={(v) =>
                    void apply({
                      type: "setSequenceTransition",
                      after_scene: props.sceneIndex,
                      kind: props.transition?.kind ?? "Dissolve",
                      duration_frames: Math.max(1, Math.round(v)),
                      direction: props.transition?.direction ?? "Left",
                    })
                  }
                />
                <label className="field">
                  <span>direction</span>
                  <select
                    value={props.transition.direction}
                    aria-label="Sequence transition direction"
                    onChange={(e) =>
                      void apply({
                        type: "setSequenceTransition",
                        after_scene: props.sceneIndex,
                        kind: props.transition?.kind ?? "Dissolve",
                        duration_frames: props.transition?.duration_frames ?? 15,
                        direction: e.target.value,
                      })
                    }
                  >
                    <option>Left</option>
                    <option>Right</option>
                    <option>Up</option>
                    <option>Down</option>
                  </select>
                </label>
              </>
            )}
          </>
        )}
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
  } else if (selection?.kind === "node") {
    const rawNode = (project.nodes ?? []).find(
      (candidate) =>
        (candidate.uid || candidate.name) === selection.uid ||
        candidate.name === selection.uid,
    );
    if (rawNode) {
      const node = normalizeNode(rawNode);
      const uid = node.uid || node.name;
      const evaluated = evaluateEditorNodes(project.nodes ?? []).find(
        (entry) => (entry.node.uid || entry.node.name) === uid,
      );
      const excluded = subtreeUids(project.nodes ?? [], uid);
      const parentOptions = (project.nodes ?? [])
        .map(normalizeNode)
        .filter((candidate) => !excluded.has(candidate.uid || candidate.name));
      const commitTags = async (value: string) => {
        const nextTags = [
          ...new Set(
            value
              .split(",")
              .map((tag) => tag.trim())
              .filter(Boolean),
          ),
        ];
        for (const tag of node.tags) {
          if (!nextTags.includes(tag)) {
            await apply({ type: "tagNode", uid, tag, present: false });
          }
        }
        for (const tag of nextTags) {
          if (!node.tags.includes(tag)) {
            await apply({ type: "tagNode", uid, tag, present: true });
          }
        }
      };
      title = `Node · ${node.name}`;
      body = (
        <>
          <TextField
            label="name"
            value={node.name}
            onCommit={(name) => void apply({ type: "renameNode", uid, name })}
          />
          <p className="muted">
            {nodeKindLabel(node.kind)} · uid {uid} · order {node.order}
            {node.parent ? ` · parent ${node.parent}` : " · root"}
          </p>
          <p className="muted node-kind-payload">{JSON.stringify(node.kind)}</p>
          <h4>Local transform</h4>
          <TransformFields
            transform={node.transform}
            onCommit={(transform) =>
              void apply({
                type: "setNodeTransform",
                uid,
                transform,
                pivot: node.pivot,
              })
            }
          />
          <Vec3Fields
            label="pivot"
            value={node.pivot}
            step={0.1}
            onCommit={(pivot) =>
              void apply({
                type: "setNodeTransform",
                uid,
                transform: node.transform,
                pivot,
              })
            }
          />
          <h4>World transform</h4>
          {evaluated ? (
            <p className="muted">
              position {formatVec3(evaluated.worldPosition)}
              {evaluated.worldTransform
                ? ` · rotation° ${formatVec3(evaluated.worldTransform.rotation_euler_deg)} · scale ${formatVec3(evaluated.worldTransform.scale)}`
                : " · rotation/scale unavailable (sheared basis)"}
              <br />
              effective: {evaluated.effectiveVisible ? "visible" : "hidden"} ·{" "}
              {evaluated.effectiveRenderEnabled ? "render" : "no-render"} ·{" "}
              {evaluated.effectiveSelectable ? "selectable" : "not selectable"} ·{" "}
              {evaluated.effectiveLocked ? "locked" : "unlocked"}
            </p>
          ) : (
            <p className="muted">World transform unavailable.</p>
          )}
          <h4>Flags</h4>
          <ToggleField
            label="visible"
            value={node.visible}
            onCommit={(visible) =>
              void apply({ type: "setNodeFlags", uid, visible })
            }
          />
          <ToggleField
            label="selectable"
            value={node.selectable}
            onCommit={(selectable) =>
              void apply({ type: "setNodeFlags", uid, selectable })
            }
          />
          <ToggleField
            label="render enabled"
            value={node.render_enabled}
            onCommit={(render_enabled) =>
              void apply({ type: "setNodeFlags", uid, render_enabled })
            }
          />
          <ToggleField
            label="locked"
            value={node.locked}
            onCommit={(locked) =>
              void apply({ type: "setNodeFlags", uid, locked })
            }
          />
          {node.locked && (
            <p className="muted">Unlock this node before other edits.</p>
          )}
          <h4>Organization</h4>
          <TextField
            label="tags (comma-separated)"
            value={node.tags.join(", ")}
            onCommit={(value) => void commitTags(value)}
          />
          <TextField
            label="layers (comma-separated)"
            value={node.layers.join(", ")}
            onCommit={(value) =>
              void apply({
                type: "setNodeLayers",
                uid,
                layers: [
                  ...new Set(
                    value
                      .split(",")
                      .map((layer) => layer.trim())
                      .filter(Boolean),
                  ),
                ],
              })
            }
          />
          <TextField
            label="active layers (comma-separated)"
            value={(project.active_layers ?? []).join(", ")}
            onCommit={(value) =>
              void apply({
                type: "setActiveLayers",
                layers: [
                  ...new Set(
                    value
                      .split(",")
                      .map((layer) => layer.trim())
                      .filter(Boolean),
                  ),
                ],
              })
            }
          />
          <label className="field wide">
            <span>parent</span>
            <select
              value={node.parent ?? ""}
              aria-label="Node parent"
              onChange={(e) =>
                void apply({
                  type: "reparentNode",
                  uid,
                  parent: e.target.value || null,
                })
              }
            >
              <option value="">(root)</option>
              {parentOptions.map((candidate) => {
                const candidateUid = candidate.uid || candidate.name;
                return (
                  <option key={candidateUid} value={candidateUid}>
                    {candidate.name} · {nodeKindLabel(candidate.kind)}
                  </option>
                );
              })}
            </select>
          </label>
          <NumField
            label="sibling order"
            value={node.order}
            onCommit={(order) =>
              void apply({
                type: "reparentNode",
                uid,
                parent: node.parent,
                order: Math.round(order),
              })
            }
          />
          <p className="muted">
            Reparenting uses this selector; drag-reparent is not implemented.
          </p>
          <h4>Components</h4>
          {node.components.length === 0 ? (
            <p className="muted">No components.</p>
          ) : (
            <ul className="plain node-components">
              {node.components.map((component) => {
                const kind = componentKindName(component);
                return (
                  <li key={kind}>
                    <span>
                      <strong>{kind}</strong>{" "}
                      <span className="muted">{JSON.stringify(component)}</span>
                    </span>
                    <button
                      className="mini"
                      onClick={() =>
                        void apply({
                          type: "removeNodeComponent",
                          uid,
                          component_kind: kind,
                        })
                      }
                    >
                      remove
                    </button>
                  </li>
                );
              })}
            </ul>
          )}
          <h4>Metadata</h4>
          {Object.keys(node.metadata).length === 0 ? (
            <p className="muted">No metadata.</p>
          ) : (
            <ul className="plain">
              {Object.entries(node.metadata).map(([key, value]) => (
                <li key={key}>
                  {key}: <span className="muted">{value}</span>
                </li>
              ))}
            </ul>
          )}
          <div className="node-actions">
            <button
              className="mini"
              onClick={() => void apply({ type: "duplicateNode", uid })}
            >
              Duplicate subtree
            </button>
            {node.kind === "Group" && (
              <button
                className="mini"
                onClick={() => void apply({ type: "ungroupNode", uid })}
              >
                Ungroup
              </button>
            )}
          </div>
        </>
      );
    }
  } else if (selection?.kind === "object") {
    const object = project.objects.find((o) => o.id === selection.id);
    if (object) {
      title = `Object · ${object.id}`;
      const c = object.material.base_color;
      const material = normalizeMaterial(object.material);
      const setMaterial = (patch: Partial<FullMaterial>) => {
        const m = { ...material, ...patch, schema_version: 2 };
        void apply({
          type: "setObjectMaterialFull",
          id: object.id,
          material: m,
          material_instance: object.material_instance ?? null,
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
          <h4>Material preset / instance</h4>
          <label className="field">
            <span>preset</span>
            <select
              value=""
              onChange={(e) => {
                const preset = MATERIAL_PRESET_VALUES[e.target.value];
                if (preset) {
                  void apply({
                    type: "setObjectMaterialFull",
                    id: object.id,
                    material: {
                      ...normalizeMaterial({ base_color: material.base_color }),
                      ...preset,
                      schema_version: 2,
                    },
                    material_instance: null,
                  });
                }
              }}
            >
              <option value="">apply preset…</option>
              {MATERIAL_PRESETS.map((name) => (
                <option key={name} value={name}>{name}</option>
              ))}
            </select>
          </label>
          <label className="field">
            <span>instance</span>
            <select
              value={object.material_instance ?? ""}
              onChange={(e) =>
                void apply({
                  type: "setObjectMaterialInstance",
                  id: object.id,
                  material_instance: e.target.value === "" ? null : e.target.value,
                })
              }
            >
              <option value="">(inline material)</option>
              {(project.material_instances ?? []).map((instance) => (
                <option key={instance.id} value={instance.id}>{instance.id}</option>
              ))}
            </select>
          </label>
          <h4>Advanced shading (schema v2)</h4>
          <SliderField label="clearcoat" value={material.clearcoat} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ clearcoat: v })} />
          <SliderField label="clearcoat roughness" value={material.clearcoat_roughness} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ clearcoat_roughness: v })} />
          <SliderField label="sheen" value={material.sheen} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ sheen: v })} />
          <ColorField label="sheen color" value={material.sheen_color} onCommit={(sheen_color) => setMaterial({ sheen_color })} />
          <SliderField label="anisotropy" value={material.anisotropy} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ anisotropy: v })} />
          <SliderField label="anisotropy rotation" value={material.anisotropy_rotation} min={0} max={360} step={1} onCommit={(v) => setMaterial({ anisotropy_rotation: v })} />
          <SliderField label="transmission" value={material.transmission} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ transmission: v })} />
          <SliderField label="ior" value={material.ior} min={1} max={2.5} step={0.01} onCommit={(v) => setMaterial({ ior: v })} />
          <SliderField label="thickness" value={material.thickness} min={0} max={4} step={0.05} onCommit={(v) => setMaterial({ thickness: v })} />
          <SliderField label="subsurface" value={material.subsurface} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ subsurface: v })} />
          <ColorField label="subsurface color" value={material.subsurface_color} onCommit={(subsurface_color) => setMaterial({ subsurface_color })} />
          <SliderField label="iridescence" value={material.iridescence} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ iridescence: v })} />
          <SliderField label="normal scale" value={material.normal_scale} min={0} max={4} step={0.05} onCommit={(v) => setMaterial({ normal_scale: v })} />
          <SliderField label="ao strength" value={material.ao_strength} min={0} max={1} step={0.01} onCommit={(v) => setMaterial({ ao_strength: v })} />
          <SliderField label="emissive intensity" value={material.emissive_intensity} min={0} max={8} step={0.1} onCommit={(v) => setMaterial({ emissive_intensity: v })} />
          <ToggleField label="premultiplied alpha" value={material.premultiplied} onCommit={(v) => setMaterial({ premultiplied: v })} />
          {(["base_color", "metallic_roughness", "normal", "occlusion", "emissive"] as const).map((slot) => (
            <label className="field" key={slot}>
              <span>{slot} texture</span>
              <select
                value={material.textures[slot] ?? ""}
                onChange={(e) =>
                  setMaterial({
                    textures: {
                      ...material.textures,
                      [slot]: e.target.value === "" ? null : e.target.value,
                    },
                  })
                }
              >
                <option value="">(none)</option>
                {(project.textures ?? []).map((texture) => (
                  <option key={texture.id} value={texture.id}>{texture.id}</option>
                ))}
              </select>
            </label>
          ))}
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
  } else if (selection?.kind === "lights") {
    title = `Lights · ${props.sceneName}`;
    body = (
      <>
        <LightsInspector lights={project.lights} apply={apply} />
        <p className="muted">
          Applies to {props.isV4 ? `scene ${props.sceneIndex + 1} (${props.sceneName})` : "this project"}.
        </p>
      </>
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
        <h4>Environment (IBL)</h4>
        <label className="field">
          <span>environment preset</span>
          <select
            value={look.environment?.preset ?? ""}
            onChange={(e) =>
              setLook({
                environment:
                  e.target.value === ""
                    ? null
                    : {
                        preset: e.target.value as EnvironmentPreset,
                        intensity: look.environment?.intensity ?? 1,
                        rotation_degrees: look.environment?.rotation_degrees ?? 0,
                        show_background: look.environment?.show_background ?? false,
                        irradiance_strength: look.environment?.irradiance_strength ?? 1,
                      },
                pbr_enabled: true,
              })
            }
          >
            <option value="">(none)</option>
            <option>Studio</option>
            <option>Daylight</option>
            <option>Night</option>
            <option>Product</option>
            <option>Stylized</option>
          </select>
        </label>
        {look.environment && (
          <>
            <SliderField label="env intensity" value={look.environment.intensity ?? 1} min={0} max={4} step={0.05} onCommit={(v) => setLook({ environment: { ...look.environment!, intensity: v } })} />
            <SliderField label="env rotation" value={look.environment.rotation_degrees ?? 0} min={0} max={360} step={1} onCommit={(v) => setLook({ environment: { ...look.environment!, rotation_degrees: v } })} />
            <ToggleField label="show background" value={look.environment.show_background ?? false} onCommit={(v) => setLook({ environment: { ...look.environment!, show_background: v } })} />
          </>
        )}
        <h4>Grading / tone mapping</h4>
        <SliderField label="temperature" value={look.temperature} min={-1} max={1} step={0.01} onCommit={(v) => setLook({ temperature: v })} />
        <SliderField label="tint" value={look.tint} min={-1} max={1} step={0.01} onCommit={(v) => setLook({ tint: v })} />
        <SliderField label="white point" value={look.white_point} min={0} max={16} step={0.1} onCommit={(v) => setLook({ white_point: v })} />
        <SliderField label="highlight rolloff" value={look.highlight_rolloff} min={0} max={2} step={0.01} onCommit={(v) => setLook({ highlight_rolloff: v })} />
        <ToggleField label="auto-exposure" value={look.auto_exposure.enabled} onCommit={(v) => setLook({ auto_exposure: { ...look.auto_exposure, enabled: v } })} />
        {look.auto_exposure.enabled && (
          <>
            <ToggleField label="lock exposure" value={look.auto_exposure.locked} onCommit={(v) => setLook({ auto_exposure: { ...look.auto_exposure, locked: v } })} />
            <SliderField label="locked exposure" value={look.auto_exposure.locked_exposure} min={0.1} max={8} step={0.05} onCommit={(v) => setLook({ auto_exposure: { ...look.auto_exposure, locked_exposure: v } })} />
            <SliderField label="target luminance" value={look.auto_exposure.target_luminance} min={0.01} max={1} step={0.01} onCommit={(v) => setLook({ auto_exposure: { ...look.auto_exposure, target_luminance: v } })} />
          </>
        )}
        <label className="field">
          <span>bloom quality</span>
          <select
            value={look.bloom.quality ?? "Medium"}
            onChange={(e) => setLook({ bloom: { ...look.bloom, quality: e.target.value as BloomQuality } })}
          >
            <option>Low</option>
            <option>Medium</option>
            <option>High</option>
            <option>Ultra</option>
          </select>
        </label>
        <h4>Depth of field</h4>
        <ToggleField label="depth of field" value={look.dof.enabled} onCommit={(v) => setLook({ dof: { ...look.dof, enabled: v } })} />
        {look.dof.enabled && (
          <>
            <SliderField label="focus distance" value={look.dof.focus_distance} min={0.1} max={40} step={0.1} onCommit={(v) => setLook({ dof: { ...look.dof, focus_distance: v } })} />
            <SliderField label="aperture f/" value={look.dof.aperture} min={0.7} max={22} step={0.1} onCommit={(v) => setLook({ dof: { ...look.dof, aperture: v } })} />
            <SliderField label="max blur" value={look.dof.max_blur} min={0} max={1} step={0.01} onCommit={(v) => setLook({ dof: { ...look.dof, max_blur: v } })} />
          </>
        )}
        <h4>Motion blur / SSAO / SSR</h4>
        <ToggleField label="velocity motion blur" value={look.motion_blur_settings.enabled} onCommit={(v) => setLook({ motion_blur_settings: { ...look.motion_blur_settings, enabled: v } })} />
        {look.motion_blur_settings.enabled && (
          <SliderField label="shutter angle" value={look.motion_blur_settings.shutter_angle} min={1} max={360} step={1} onCommit={(v) => setLook({ motion_blur_settings: { ...look.motion_blur_settings, shutter_angle: v } })} />
        )}
        <ToggleField label="SSAO" value={look.ssao.enabled} onCommit={(v) => setLook({ ssao: { ...look.ssao, enabled: v } })} />
        {look.ssao.enabled && (
          <>
            <SliderField label="ssao radius" value={look.ssao.radius} min={0.05} max={4} step={0.05} onCommit={(v) => setLook({ ssao: { ...look.ssao, radius: v } })} />
            <SliderField label="ssao intensity" value={look.ssao.intensity} min={0} max={4} step={0.05} onCommit={(v) => setLook({ ssao: { ...look.ssao, intensity: v } })} />
          </>
        )}
        <ToggleField label="SSR" value={look.ssr.enabled} onCommit={(v) => setLook({ ssr: { ...look.ssr, enabled: v } })} />
        {look.ssr.enabled && (
          <SliderField label="ssr intensity" value={look.ssr.intensity} min={0} max={4} step={0.05} onCommit={(v) => setLook({ ssr: { ...look.ssr, intensity: v } })} />
        )}
        <h4>Lens / shadow quality</h4>
        <SliderField label="grain" value={look.lens.grain_amount} min={0} max={1} step={0.01} onCommit={(v) => setLook({ lens: { ...look.lens, grain_amount: v } })} />
        <SliderField label="chromatic aberration" value={look.lens.chromatic_aberration} min={0} max={1} step={0.01} onCommit={(v) => setLook({ lens: { ...look.lens, chromatic_aberration: v } })} />
        <SliderField label="lens distortion" value={look.lens.distortion} min={-1} max={1} step={0.01} onCommit={(v) => setLook({ lens: { ...look.lens, distortion: v } })} />
        <SliderField label="contact shadows" value={look.shadow.contact_strength} min={0} max={1} step={0.01} onCommit={(v) => setLook({ shadow: { ...look.shadow, contact_strength: v } })} />
        <SliderField label="shadow softness (PCSS)" value={look.shadow.softness} min={0} max={4} step={0.05} onCommit={(v) => setLook({ shadow: { ...look.shadow, softness: v } })} />
        <SliderField label="shadow normal bias" value={look.shadow.normal_bias} min={0} max={0.5} step={0.005} onCommit={(v) => setLook({ shadow: { ...look.shadow, normal_bias: v } })} />
        <label className="field">
          <span>debug view</span>
          <select
            value={look.debug_view}
            onChange={(e) => setLook({ debug_view: e.target.value as DebugView })}
          >
            {["None", "Beauty", "Normals", "Uv", "BaseColor", "Metallic", "Roughness", "Lights", "ShadowMask", "Depth", "Alpha", "ObjectId", "Velocity", "Environment"].map((name) => (
              <option key={name}>{name}</option>
            ))}
          </select>
        </label>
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
  markers: Marker[];
  regions: Region[];
  inPoint: number | null;
  outPoint: number | null;
  loopRegion: { start: number; end: number; label: string } | null;
  onDropAsset: (
    payload: { id: string; path: string; kind: string },
    globalFrame: number,
  ) => void;
  t: Translate;
}) {
  const { project, zoom } = props;
  const [drag, setDrag] = useState<{ clip: TimelineClip; span: ClipSpan } | null>(null);
  const [followPlayhead, setFollowPlayhead] = useState(false);
  const scrollRef = useRef<HTMLDivElement>(null);

  // Wave 12: playhead-follow paging (pure math in animation.ts).
  useEffect(() => {
    const el = scrollRef.current;
    if (!followPlayhead || !el) return;
    el.scrollLeft = playheadFollowScroll({
      playheadFrame: props.playhead,
      pxPerFrame: zoom,
      viewportWidthPx: el.clientWidth,
      scrollLeftPx: el.scrollLeft,
    });
  }, [followPlayhead, props.playhead, zoom]);

  const fitTimeline = () => {
    const el = scrollRef.current;
    if (!el) return;
    props.setZoom(
      fitZoomPxPerFrame(props.totalFrames, el.clientWidth, {
        min: 0.4,
        max: 8,
        paddingPx: 80,
      }),
    );
    el.scrollLeft = 0;
  };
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
        <strong>{props.t("timeline")}</strong>
        <button onClick={props.onSplit} title="Split selected clip at playhead" aria-label={props.t("split")}>
          {props.t("split")}
        </button>
        <button onClick={props.onDuplicate} aria-label={props.t("duplicate")}>{props.t("duplicate")}</button>
        <button onClick={props.onDelete} aria-label={props.t("delete")}>{props.t("delete")}</button>
        <label>
          <input
            type="checkbox"
            checked={props.snap}
            onChange={(e) => props.setSnap(e.target.checked)}
          />{" "}
          {props.t("snap")}
        </label>
        <label>
          {props.t("zoom")}
          <input
            type="range"
            min={0.4}
            max={8}
            step={0.1}
            value={zoom}
            onChange={(e) => props.setZoom(Number(e.target.value))}
          />
        </label>
        <button
          className="mini"
          aria-label="Zoom timeline out"
          onClick={() => props.setZoom(Math.max(0.4, zoom / 1.25))}
        >
          −
        </button>
        <button
          className="mini"
          aria-label="Zoom timeline in"
          onClick={() => props.setZoom(Math.min(8, zoom * 1.25))}
        >
          +
        </button>
        <button className="mini" aria-label="Fit timeline to width" onClick={fitTimeline}>
          {props.t("fit")}
        </button>
        <label>
          <input
            type="checkbox"
            checked={followPlayhead}
            onChange={(e) => setFollowPlayhead(e.target.checked)}
          />{" "}
          {props.t("followPlayhead")}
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
        <div className="timeline-scroll" ref={scrollRef}>
          <div className="timeline-lanes" style={{ width: laneWidth }}>
            <div className="ruler" onPointerDown={scrub}>
              {ticks.map((f) => (
                <span key={f} className="tick" style={{ left: frameToPx(f, zoom) }}>
                  {f} · {frameToTimecode(f, project.fps)}
                </span>
              ))}
              {props.regions.map((region, index) => (
                <span
                  key={`region-${region.uid ?? index}`}
                  className="ruler-region"
                  style={{
                    left: frameToPx(region.start_frame, zoom),
                    width: Math.max(4, frameToPx(region.end_frame - region.start_frame, zoom)),
                    background: colorCss(region.color),
                  }}
                  title={`Region ${region.name} · ${region.start_frame}..${region.end_frame}`}
                />
              ))}
              {props.markers.map((marker, index) => (
                <button
                  key={`marker-${marker.uid ?? index}`}
                  className="ruler-marker"
                  style={{
                    left: frameToPx(marker.frame, zoom),
                    background: colorCss(marker.color),
                  }}
                  title={`Marker ${marker.name} · frame ${marker.frame}${marker.note ? ` · ${marker.note}` : ""}`}
                  aria-label={`Jump to marker ${marker.name} at frame ${marker.frame}`}
                  onPointerDown={(e) => e.stopPropagation()}
                  onClick={() => props.setPlayhead(marker.frame)}
                />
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
                onDragOver={(e) => {
                  if (e.dataTransfer.types.includes(ASSET_DRAG_TYPE)) e.preventDefault();
                }}
                onDrop={(e) => {
                  const raw = e.dataTransfer.getData(ASSET_DRAG_TYPE);
                  if (!raw) return;
                  e.preventDefault();
                  e.stopPropagation();
                  const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
                  const frame = pxToFrame(e.clientX - rect.left, zoom);
                  try {
                    props.onDropAsset(
                      JSON.parse(raw) as { id: string; path: string; kind: string },
                      frame,
                    );
                  } catch {
                    // Malformed drag payload: ignore the drop.
                  }
                }}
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
            {props.regions.map((region, index) => (
              <div
                key={`region-band-${region.uid ?? index}`}
                className={
                  props.loopRegion &&
                  props.loopRegion.start === region.start_frame &&
                  props.loopRegion.end === region.end_frame
                    ? "region-band looping"
                    : "region-band"
                }
                style={{
                  left: frameToPx(region.start_frame, zoom),
                  width: Math.max(2, frameToPx(region.end_frame - region.start_frame, zoom)),
                  borderColor: colorCss(region.color),
                }}
                title={`Region ${region.name} · ${region.start_frame}..${region.end_frame}`}
              >
                <span>{region.name}</span>
              </div>
            ))}
            {props.inPoint !== null && props.outPoint !== null && props.outPoint > props.inPoint && (
              <div
                className="inout-band"
                style={{
                  left: frameToPx(props.inPoint, zoom),
                  width: frameToPx(props.outPoint - props.inPoint, zoom),
                }}
                title={`In ${props.inPoint} · Out ${props.outPoint}`}
              />
            )}
            <div className="playhead" style={{ left: frameToPx(props.playhead, zoom) }} />
          </div>
        </div>
      </div>
    </>
  );
}
