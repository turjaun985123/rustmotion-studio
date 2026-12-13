import type {
  Edit,
  Project,
  RecoveryInfo,
  Selection,
  SessionState,
  ValidationReport,
} from "./types";

// Typed command/event store: every project mutation, selection,
// playhead move and playback change flows through dispatch().
// Async work (bridge edit/undo/redo) is injected as handlers so
// the store itself is environment-agnostic and unit-testable;
// App supplies Tauri-bridge or demo-mode handlers. Each dispatch
// appends to the session event log with a human-readable summary.

export interface StoreEvent {
  seq: number;
  kind: "edit" | "undo" | "redo" | "session" | "error" | "info";
  summary: string;
  at: number;
}

export interface StoreError {
  seq: number;
  code: string;
  message: string;
  at: number;
}

export interface LoopRegion {
  start: number;
  end: number;
  label: string;
}

export interface EditorState {
  project: Project;
  dirty: boolean;
  canUndo: boolean;
  canRedo: boolean;
  validation: ValidationReport | null;
  projectDir: string;
  recovery: RecoveryInfo | null;
  selection: Selection;
  playhead: number;
  playing: boolean;
  /** Wave 5 review mode: edit/undo/redo dispatch is blocked,
   * navigation, playback and comments stay available. */
  reviewMode: boolean;
  loopRegion: LoopRegion | null;
  inPoint: number | null;
  outPoint: number | null;
  events: StoreEvent[];
  errors: StoreError[];
  /** Bumps on every project change; preview cache keys use it. */
  revision: number;
  lastEditAt: number | null;
  lastSavedAt: number | null;
  lastAutosaveAt: number | null;
}

/** What an async handler returns to adopt into the store. */
export interface SessionPatch {
  project: Project;
  dirty: boolean;
  canUndo: boolean;
  canRedo: boolean;
  validation?: ValidationReport | null;
  projectDir?: string;
  recovery?: RecoveryInfo | null;
}

export interface StoreHandlers {
  applyEdit: (edit: Edit, state: EditorState) => Promise<SessionPatch>;
  undo: (state: EditorState) => Promise<SessionPatch | null>;
  redo: (state: EditorState) => Promise<SessionPatch | null>;
}

export type StoreCommand =
  | { type: "edit"; edit: Edit }
  | { type: "undo" }
  | { type: "redo" }
  | { type: "select"; selection: Selection }
  | { type: "seek"; frame: number }
  | { type: "step"; delta: number; totalFrames: number }
  | { type: "tick"; totalFrames: number }
  | { type: "play" }
  | { type: "pause" }
  | { type: "togglePlay" }
  | { type: "setReviewMode"; enabled: boolean }
  | { type: "setLoopRegion"; region: LoopRegion | null }
  | { type: "setInPoint"; frame: number | null }
  | { type: "setOutPoint"; frame: number | null }
  | { type: "adoptSession"; session: SessionState; summary: string }
  | { type: "resetProject"; project: Project; summary: string }
  | { type: "markSaved"; at: number }
  | { type: "markAutosaved"; at: number }
  | { type: "log"; kind: StoreEvent["kind"]; summary: string }
  | { type: "reportError"; code: string; message: string }
  | { type: "dismissError"; seq: number };

const EVENT_CAP = 200;

export class EditorStore {
  private state: EditorState;
  private listeners = new Set<() => void>();
  private seq = 0;

  constructor(
    initialProject: Project,
    private handlers: StoreHandlers,
    private now: () => number = () => Date.now(),
  ) {
    this.state = {
      project: initialProject,
      dirty: false,
      canUndo: false,
      canRedo: false,
      validation: null,
      projectDir: "",
      recovery: null,
      selection: { kind: "dialogue", index: 0 },
      playhead: 50,
      playing: false,
      reviewMode: false,
      loopRegion: null,
      inPoint: null,
      outPoint: null,
      events: [],
      errors: [],
      revision: 0,
      lastEditAt: null,
      lastSavedAt: null,
      lastAutosaveAt: null,
    };
  }

  getState = (): EditorState => this.state;

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  private set(patch: Partial<EditorState>): void {
    this.state = { ...this.state, ...patch };
    for (const listener of this.listeners) listener();
  }

  private log(kind: StoreEvent["kind"], summary: string): StoreEvent[] {
    const event: StoreEvent = { seq: ++this.seq, kind, summary, at: this.now() };
    return [...this.state.events, event].slice(-EVENT_CAP);
  }

  private adoptPatch(patch: SessionPatch): Partial<EditorState> {
    return {
      project: patch.project,
      dirty: patch.dirty,
      canUndo: patch.canUndo,
      canRedo: patch.canRedo,
      validation: patch.validation !== undefined ? patch.validation : this.state.validation,
      projectDir: patch.projectDir !== undefined ? patch.projectDir : this.state.projectDir,
      recovery: patch.recovery !== undefined ? patch.recovery : this.state.recovery,
      revision: this.state.revision + 1,
    };
  }

  async dispatch(command: StoreCommand): Promise<void> {
    // Review-mode guard: project mutations are refused (and
    // logged) while navigation/playback/comments keep working.
    if (this.state.reviewMode && reviewModeBlocks(command)) {
      this.set({
        events: this.log(
          "info",
          `Blocked ${command.type} in review mode (edits are locked)`,
        ),
      });
      return;
    }
    switch (command.type) {
      case "setReviewMode":
        this.set({
          reviewMode: command.enabled,
          events: this.log(
            "info",
            command.enabled ? "Review mode on (edits locked)" : "Review mode off",
          ),
        });
        return;
      case "edit": {
        const patch = await this.handlers.applyEdit(command.edit, this.state);
        this.set({
          ...this.adoptPatch(patch),
          lastEditAt: this.now(),
          events: this.log("edit", summarizeEdit(command.edit)),
        });
        return;
      }
      case "undo":
      case "redo": {
        const patch =
          command.type === "undo"
            ? await this.handlers.undo(this.state)
            : await this.handlers.redo(this.state);
        if (!patch) return;
        this.set({
          ...this.adoptPatch(patch),
          lastEditAt: this.now(),
          events: this.log(command.type, command.type === "undo" ? "Undo" : "Redo"),
        });
        return;
      }
      case "select":
        this.set({ selection: command.selection });
        return;
      case "seek":
        this.set({ playhead: Math.max(0, Math.round(command.frame)) });
        return;
      case "step": {
        const max = Math.max(0, command.totalFrames - 1);
        this.set({
          playhead: Math.max(0, Math.min(max, this.state.playhead + command.delta)),
        });
        return;
      }
      case "tick": {
        const { loopRegion, playhead } = this.state;
        let next = playhead + 1;
        if (loopRegion && next >= loopRegion.end) next = loopRegion.start;
        else if (!loopRegion && next >= Math.max(1, command.totalFrames)) next = 0;
        this.set({ playhead: next });
        return;
      }
      case "play":
        this.set({ playing: true });
        return;
      case "pause":
        this.set({ playing: false });
        return;
      case "togglePlay":
        this.set({ playing: !this.state.playing });
        return;
      case "setLoopRegion":
        this.set({ loopRegion: command.region });
        return;
      case "setInPoint":
        this.set({ inPoint: command.frame });
        return;
      case "setOutPoint":
        this.set({ outPoint: command.frame });
        return;
      case "adoptSession": {
        const s = command.session;
        this.set({
          project: s.project,
          dirty: s.dirty,
          canUndo: s.can_undo,
          canRedo: s.can_redo,
          validation: s.validation,
          projectDir: s.project_dir,
          recovery: s.recovery ?? null,
          revision: this.state.revision + 1,
          events: this.log("session", command.summary),
        });
        return;
      }
      case "resetProject":
        this.set({
          project: command.project,
          dirty: false,
          canUndo: false,
          canRedo: false,
          validation: null,
          recovery: null,
          loopRegion: null,
          inPoint: null,
          outPoint: null,
          revision: this.state.revision + 1,
          events: this.log("session", command.summary),
        });
        return;
      case "markSaved":
        this.set({
          dirty: false,
          lastSavedAt: command.at,
          events: this.log("session", "Saved project"),
        });
        return;
      case "markAutosaved":
        this.set({
          lastAutosaveAt: command.at,
          events: this.log("session", "Autosaved recovery copy"),
        });
        return;
      case "log":
        this.set({ events: this.log(command.kind, command.summary) });
        return;
      case "reportError": {
        const error: StoreError = {
          seq: ++this.seq,
          code: command.code,
          message: command.message,
          at: this.now(),
        };
        this.set({
          errors: [...this.state.errors, error].slice(-5),
          events: this.log("error", `${command.code}: ${command.message}`),
        });
        return;
      }
      case "dismissError":
        this.set({ errors: this.state.errors.filter((e) => e.seq !== command.seq) });
        return;
    }
  }
}

/** Commands review mode locks out: anything that mutates the
 * project. Navigation (seek/step/select/play), session adoption
 * and logging stay available so reviewers can look around. */
export function reviewModeBlocks(command: StoreCommand): boolean {
  return (
    command.type === "edit" || command.type === "undo" || command.type === "redo"
  );
}

/** Autosave decision: only in Tauri mode, only when dirty, at
 * most once per interval since the last autosave (or edit). */
export function shouldAutosave(options: {
  tauri: boolean;
  dirty: boolean;
  now: number;
  lastAutosaveAt: number | null;
  intervalMs?: number;
}): boolean {
  if (!options.tauri || !options.dirty) return false;
  const interval = options.intervalMs ?? 30_000;
  if (options.lastAutosaveAt === null) return true;
  return options.now - options.lastAutosaveAt >= interval;
}

/** Human-readable one-line summary of an edit for the event log. */
export function summarizeEdit(edit: Edit): string {
  switch (edit.type) {
    case "inScene":
      return `${summarizeEdit(edit.edit)} (scene ${edit.scene + 1})`;
    case "byUid":
      return summarizeEdit(edit.edit);
    case "moveAction":
      return `Move action #${edit.index + 1} to frame ${edit.start_frame}`;
    case "trimAction":
      return `Trim action #${edit.index + 1} to ${edit.start_frame}..${edit.start_frame + edit.duration_frames}`;
    case "setAction":
      return `Set action #${edit.index + 1} clip ${edit.clip}`;
    case "splitAction":
      return `Split action #${edit.index + 1} at frame ${edit.at_frame}`;
    case "duplicateAction":
      return `Duplicate action #${edit.index + 1}`;
    case "deleteAction":
      return `Delete action #${edit.index + 1}`;
    case "moveAudio":
      return `Move audio #${edit.index + 1} to frame ${edit.start_frame}`;
    case "trimAudio":
      return `Trim audio #${edit.index + 1}`;
    case "setAudio":
      return `Set audio #${edit.index + 1} gain/fades`;
    case "splitAudio":
      return `Split audio #${edit.index + 1} at frame ${edit.at_frame}`;
    case "duplicateAudio":
      return `Duplicate audio #${edit.index + 1}`;
    case "deleteAudio":
      return `Delete audio #${edit.index + 1}`;
    case "moveDialogue":
      return `Move dialogue #${edit.index + 1} to frame ${edit.start_frame}`;
    case "trimDialogue":
      return `Trim dialogue #${edit.index + 1}`;
    case "editDialogue":
      return `Edit dialogue #${edit.index + 1} text`;
    case "duplicateDialogue":
      return `Duplicate dialogue #${edit.index + 1}`;
    case "deleteDialogue":
      return `Delete dialogue #${edit.index + 1}`;
    case "moveCue":
      return `Move cue #${edit.index + 1} to frame ${edit.start_frame}`;
    case "trimCue":
      return `Trim cue #${edit.index + 1}`;
    case "editCueText":
      return `Edit cue #${edit.index + 1} text`;
    case "duplicateCue":
      return `Duplicate cue #${edit.index + 1}`;
    case "deleteCue":
      return `Delete cue #${edit.index + 1}`;
    case "moveLayer":
      return `Move layer #${edit.index + 1} to frame ${edit.start_frame}`;
    case "trimLayer":
      return `Trim layer #${edit.index + 1}`;
    case "setLayer":
      return `Set layer #${edit.index + 1} opacity/position`;
    case "splitLayer":
      return `Split layer #${edit.index + 1} at frame ${edit.at_frame}`;
    case "duplicateLayer":
      return `Duplicate layer #${edit.index + 1}`;
    case "deleteLayer":
      return `Delete layer #${edit.index + 1}`;
    case "setObjectTransform":
      return `Move object ${edit.id}`;
    case "setObjectColor":
      return `Set object ${edit.id} color`;
    case "setObjectMaterial":
      return `Set object ${edit.id} material`;
    case "setLook":
      return `Set look (${edit.look.render_profile} profile)`;
    case "setCharacterTransform":
      return `Move character ${edit.id}`;
    case "setCamera":
      return "Set camera";
    case "setSubtitleStyle":
      return "Set subtitle style";
    case "setProjectSettings":
      return `Set project settings (${edit.name})`;
    case "addScene":
      return `Add scene ${edit.id}`;
    case "removeScene":
      return `Delete scene ${edit.index + 1}`;
    case "reorderScene":
      return `Move scene ${edit.from + 1} to ${edit.to + 1}`;
    case "duplicateScene":
      return `Duplicate scene ${edit.index + 1}`;
    case "renameScene":
      return `Rename scene ${edit.index + 1} to ${edit.name}`;
    case "setSceneDuration":
      return `Set scene ${edit.index + 1} duration ${edit.duration_frames}f`;
    case "setSequenceTransition":
      return edit.kind
        ? `Set ${edit.kind} transition after scene ${edit.after_scene + 1}`
        : `Remove transition after scene ${edit.after_scene + 1}`;
    case "addMarker":
      return `Add marker "${edit.name}" at frame ${edit.frame}`;
    case "updateMarker":
      return `Update marker "${edit.name}" (frame ${edit.frame})`;
    case "deleteMarker":
      return `Delete marker #${edit.index + 1}`;
    case "addRegion":
      return `Add region "${edit.name}" ${edit.start_frame}..${edit.end_frame}`;
    case "updateRegion":
      return `Update region "${edit.name}" ${edit.start_frame}..${edit.end_frame}`;
    case "deleteRegion":
      return `Delete region #${edit.index + 1}`;
    case "setLights":
      return `Set lights (${edit.lights.point.length} point, ${edit.lights.spot.length} spot)`;
    case "setTrackKeys":
      return `Set ${edit.target} ${edit.property} keys (${edit.keys.length} keys)`;
    case "addCharacter":
      return `Add character ${edit.id} (${edit.asset})`;
    case "addAudio":
      return `Add audio ${edit.id} at frame ${edit.start_frame}`;
    case "addImageLayer":
      return `Add image layer ${edit.id} at frame ${edit.start_frame}`;
    case "addNode":
      return `Add node ${edit.node.name}`;
    case "deleteNode":
      return `Delete node ${edit.uid}`;
    case "duplicateNode":
      return `Duplicate node ${edit.uid}`;
    case "setNodeTransform":
      return `Move node ${edit.uid}`;
    case "reparentNode":
      return `Reparent node ${edit.uid}`;
    case "groupNodes":
      return `Group ${edit.uids.length} nodes as ${edit.name}`;
    case "ungroupNode":
      return `Ungroup node ${edit.uid}`;
    case "setNodeFlags":
      return `Set node ${edit.uid} flags`;
    case "tagNode":
      return `${edit.present ? "Tag" : "Untag"} node ${edit.uid} ${edit.tag}`;
    case "setNodeLayers":
      return `Set node ${edit.uid} layers`;
    case "setNodeMetadata":
      return `Set node ${edit.uid} metadata ${edit.key}`;
    case "renameNode":
      return `Rename node ${edit.uid} to ${edit.name}`;
    case "setNodeComponent":
      return `Set node ${edit.uid} component`;
    case "removeNodeComponent":
      return `Remove node ${edit.uid} ${edit.component_kind} component`;
    case "instantiatePrefab":
      return `Instantiate prefab ${edit.prefab} as ${edit.name}`;
    case "addSceneRefNode":
      return `Add scene reference ${edit.name} to ${edit.target_scene}`;
    case "addPrefab":
      return `Add prefab ${edit.prefab.id}`;
    case "deletePrefab":
      return `Delete prefab ${edit.id}`;
    case "setSimulation":
      return `Set simulation (${edit.simulation.bodies?.length ?? 0} bodies)`;
    case "upsertSimBody":
      return `Upsert sim body ${edit.body.id}`;
    case "deleteSimBody":
      return `Delete sim body ${edit.id}`;
    case "upsertSimJoint":
      return `Upsert sim joint ${edit.joint.id}`;
    case "upsertSimEmitter":
      return `Upsert sim emitter ${edit.emitter.id}`;
    case "setActiveLayers":
      return `Set active layers (${edit.layers.length})`;
    case "setObjectMaterialFull":
      return `Set ${edit.id} material (schema v2)`;
    case "setObjectMaterialInstance":
      return edit.material_instance
        ? `Set ${edit.id} material instance ${edit.material_instance}`
        : `Clear ${edit.id} material instance`;
    case "setMaterialLibrary":
      return `Set material library (${edit.textures.length} textures, ${edit.materials.length} materials, ${edit.material_instances.length} instances)`;
  }
}
