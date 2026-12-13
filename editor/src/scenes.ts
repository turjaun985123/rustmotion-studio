import type { Project, Scene, SequenceTransition } from "./types";

// Multi-scene sequence math (format v4): pure functions shared by
// the scene switcher, the timeline bands and the unit tests.
//
// Layout rule: scenes play back to back, except a sequence
// transition after scene i overlaps the last `duration_frames`
// of scene i with the first frames of scene i+1. So
//   start[0]   = 0
//   start[i+1] = start[i] + duration[i] - transitionAfter(i)
//   total      = sum(durations) - sum(transition durations)
// A v3 project (no scenes) is one implicit scene spanning
// `duration_frames`; every helper degrades to that.

export function hasScenes(project: Project): boolean {
  return Array.isArray(project.scenes) && project.scenes.length > 0;
}

export function sceneCount(project: Project): number {
  return hasScenes(project) ? (project.scenes as Scene[]).length : 1;
}

/**
 * The transition overlapping scene `index` into the next scene,
 * if any (`after_scene` is the outgoing scene's index);
 * a transition after the last scene has no successor and is
 * ignored by the layout math.
 */
export function transitionAfter(
  project: Project,
  index: number,
): SequenceTransition | undefined {
  if (!hasScenes(project)) return undefined;
  const scenes = project.scenes as Scene[];
  if (index < 0 || index >= scenes.length - 1) return undefined;
  return (project.sequence_transitions ?? []).find(
    (t) => t.after_scene === index,
  );
}

function overlapAfter(project: Project, index: number): number {
  const t = transitionAfter(project, index);
  return t ? Math.max(0, t.duration_frames) : 0;
}

/** Global start frame of every scene (v3: `[0]`). */
export function sceneStarts(project: Project): number[] {
  if (!hasScenes(project)) return [0];
  const scenes = project.scenes as Scene[];
  const starts: number[] = [];
  let cursor = 0;
  scenes.forEach((scene, index) => {
    starts.push(cursor);
    cursor += scene.duration_frames - overlapAfter(project, index);
  });
  return starts;
}

/**
 * Total sequence length in frames. For v4 this is computed from
 * the scenes (the stored `duration_frames` is only a mirror);
 * for v3 it is `duration_frames`.
 */
export function totalDuration(project: Project): number {
  if (!hasScenes(project)) return project.duration_frames;
  const scenes = project.scenes as Scene[];
  const starts = sceneStarts(project);
  const last = scenes.length - 1;
  return starts[last] + scenes[last].duration_frames;
}

export interface SceneAtFrame {
  /** Primary scene: the outgoing scene while a transition overlaps. */
  sceneIndex: number;
  /** Frame within `sceneIndex`. */
  localFrame: number;
  /** Present while `globalFrame` is inside a transition overlap. */
  transition?: {
    fromIndex: number;
    toIndex: number;
    /** 0 at overlap start, approaching 1 at the outgoing scene's end. */
    progress: number;
    kind: string;
  };
}

/**
 * Resolve a global frame to its scene. The frame is clamped into
 * [0, total - 1]. During a transition overlap the outgoing scene
 * stays primary (its local frame keeps counting to its end) and
 * `transition.progress` says how far the blend has run; the
 * incoming scene becomes primary at the outgoing scene's end.
 */
export function sceneAtFrame(project: Project, globalFrame: number): SceneAtFrame {
  const total = totalDuration(project);
  const frame = Math.max(0, Math.min(globalFrame, Math.max(0, total - 1)));
  if (!hasScenes(project)) return { sceneIndex: 0, localFrame: frame };
  const scenes = project.scenes as Scene[];
  const starts = sceneStarts(project);
  for (let i = 0; i < scenes.length; i += 1) {
    const end = starts[i] + scenes[i].duration_frames;
    if (frame < end || i === scenes.length - 1) {
      const localFrame = frame - starts[i];
      const t = transitionAfter(project, i);
      if (t && t.duration_frames > 0 && frame >= starts[i + 1]) {
        return {
          sceneIndex: i,
          localFrame,
          transition: {
            fromIndex: i,
            toIndex: i + 1,
            progress: (frame - starts[i + 1]) / t.duration_frames,
            kind: t.kind,
          },
        };
      }
      return { sceneIndex: i, localFrame };
    }
  }
  // Unreachable given the clamp, but keep the function total.
  const last = scenes.length - 1;
  return { sceneIndex: last, localFrame: frame - starts[last] };
}

export interface TransitionSpan {
  fromIndex: number;
  toIndex: number;
  /** Global frame where the overlap begins (incoming scene start). */
  start: number;
  /** Global frame where the overlap ends (outgoing scene end). */
  end: number;
  duration: number;
  kind: string;
}

/** Global spans of every transition overlap, for timeline shading. */
export function transitionSpans(project: Project): TransitionSpan[] {
  if (!hasScenes(project)) return [];
  const scenes = project.scenes as Scene[];
  const starts = sceneStarts(project);
  const spans: TransitionSpan[] = [];
  for (let i = 0; i < scenes.length - 1; i += 1) {
    const t = transitionAfter(project, i);
    if (t && t.duration_frames > 0) {
      spans.push({
        fromIndex: i,
        toIndex: i + 1,
        start: starts[i + 1],
        end: starts[i] + scenes[i].duration_frames,
        duration: t.duration_frames,
        kind: t.kind,
      });
    }
  }
  return spans;
}

/** Global frame for a scene-local frame. */
export function localToGlobal(
  project: Project,
  sceneIndex: number,
  localFrame: number,
): number {
  const starts = sceneStarts(project);
  const start = starts[Math.max(0, Math.min(sceneIndex, starts.length - 1))] ?? 0;
  return start + localFrame;
}

/**
 * A Project-shaped view whose entity arrays come from one scene,
 * so hierarchy/inspector/viewport code written for v3 keeps
 * working per-scene. Project-level fields (name, fps, subtitle
 * style, assets, scenes) pass through; `duration_frames` becomes
 * the scene duration. Returns the project itself for v3.
 */
export function projectForScene(project: Project, sceneIndex: number): Project {
  if (!hasScenes(project)) return project;
  const scenes = project.scenes as Scene[];
  const scene = scenes[Math.max(0, Math.min(sceneIndex, scenes.length - 1))];
  return {
    ...project,
    duration_frames: scene.duration_frames,
    background: scene.background,
    camera: scene.camera,
    lights: scene.lights,
    objects: scene.objects,
    tracks: scene.tracks,
    characters: scene.characters,
    actions: scene.actions,
    camera_track: scene.camera_track,
    audio_clips: scene.audio_clips,
    dialogue: scene.dialogue,
    subtitle_cues: scene.subtitle_cues,
    layers: scene.layers,
    transitions: scene.transitions,
    nodes: scene.nodes ?? [],
    active_layers: scene.active_layers ?? [],
    look: scene.look ?? project.look,
    animation: scene.animation ?? project.animation,
  };
}
