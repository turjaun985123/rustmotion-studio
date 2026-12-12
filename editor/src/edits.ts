import type { Edit, Project, WordTiming } from "./types";

// Demo-mode edit application: mirrors rm-editor-bridge::apply_edit
// operation for operation, in-memory. The Tauri app never uses
// this — it sends the same Edit JSON to Rust, which validates.
// Demo mode applies the same structural rules it can check cheaply
// (index range, split inside clip, non-empty dialogue text) and
// throws with the same style of message.

function clone(project: Project): Project {
  return JSON.parse(JSON.stringify(project)) as Project;
}

function checkIndex(len: number, index: number, what: string): void {
  if (index < 0 || index >= len) {
    throw new Error(`${what} index ${index} out of range (${len} items)`);
  }
}

function shiftWords(words: WordTiming[], delta: number): void {
  for (const word of words) {
    word.start_frame = Math.max(0, word.start_frame + delta);
    word.end_frame = Math.max(0, word.end_frame + delta);
  }
}

function uniqueId(base: string, project: Project): string {
  const taken = (id: string) =>
    project.audio_clips.some((c) => c.id === id) ||
    project.layers.some((l) => l.id === id) ||
    project.objects.some((o) => o.id === id) ||
    project.characters.some((c) => c.id === id);
  if (!taken(base)) return base;
  for (let n = 2; ; n += 1) {
    const candidate = `${base}-${n}`;
    if (!taken(candidate)) return candidate;
  }
}

export function applyEditDemo(project: Project, edit: Edit): Project {
  const next = clone(project);
  switch (edit.type) {
    case "moveAction":
      checkIndex(next.actions.length, edit.index, "action");
      next.actions[edit.index].start_frame = edit.start_frame;
      break;
    case "trimAction":
      checkIndex(next.actions.length, edit.index, "action");
      next.actions[edit.index].start_frame = edit.start_frame;
      next.actions[edit.index].duration_frames = edit.duration_frames;
      break;
    case "setAction":
      checkIndex(next.actions.length, edit.index, "action");
      Object.assign(next.actions[edit.index], {
        clip: edit.clip,
        speed: edit.speed,
        blend_in_frames: edit.blend_in_frames,
        loop_mode: edit.loop_mode,
      });
      break;
    case "splitAction": {
      checkIndex(next.actions.length, edit.index, "action");
      const action = next.actions[edit.index];
      const end = action.start_frame + action.duration_frames;
      if (edit.at_frame <= action.start_frame || edit.at_frame >= end) {
        throw new Error(
          `split frame ${edit.at_frame} must be inside action ${action.start_frame}..${end}`,
        );
      }
      const second = { ...action, start_frame: edit.at_frame, duration_frames: end - edit.at_frame, blend_in_frames: 0 };
      action.duration_frames = edit.at_frame - action.start_frame;
      next.actions.splice(edit.index + 1, 0, second);
      break;
    }
    case "duplicateAction": {
      checkIndex(next.actions.length, edit.index, "action");
      const copy = { ...next.actions[edit.index] };
      copy.start_frame += copy.duration_frames;
      copy.blend_in_frames = 0;
      next.actions.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteAction":
      checkIndex(next.actions.length, edit.index, "action");
      next.actions.splice(edit.index, 1);
      break;
    case "moveAudio":
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      next.audio_clips[edit.index].start_frame = edit.start_frame;
      break;
    case "trimAudio":
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      next.audio_clips[edit.index].start_frame = edit.start_frame;
      next.audio_clips[edit.index].duration_frames = edit.duration_frames;
      break;
    case "setAudio":
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      Object.assign(next.audio_clips[edit.index], {
        gain_db: edit.gain_db,
        fade_in_frames: edit.fade_in_frames,
        fade_out_frames: edit.fade_out_frames,
      });
      break;
    case "splitAudio": {
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      const clip = next.audio_clips[edit.index];
      if (clip.duration_frames === null) {
        throw new Error("cannot split an audio clip with implicit duration; set duration first");
      }
      const end = clip.start_frame + clip.duration_frames;
      if (edit.at_frame <= clip.start_frame || edit.at_frame >= end) {
        throw new Error(`split frame ${edit.at_frame} must be inside audio clip ${clip.start_frame}..${end}`);
      }
      const second = {
        ...clip,
        id: uniqueId(`${clip.id}-b`, next),
        start_frame: edit.at_frame,
        duration_frames: end - edit.at_frame,
        trim_start_seconds:
          clip.trim_start_seconds + (edit.at_frame - clip.start_frame) / Math.max(next.fps, 1),
        fade_in_frames: 0,
      };
      clip.duration_frames = edit.at_frame - clip.start_frame;
      clip.fade_out_frames = 0;
      next.audio_clips.splice(edit.index + 1, 0, second);
      break;
    }
    case "duplicateAudio": {
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      const copy = { ...next.audio_clips[edit.index] };
      copy.id = uniqueId(`${copy.id}-copy`, next);
      if (copy.duration_frames !== null) copy.start_frame += copy.duration_frames;
      next.audio_clips.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteAudio":
      checkIndex(next.audio_clips.length, edit.index, "audio clip");
      next.audio_clips.splice(edit.index, 1);
      break;
    case "moveDialogue": {
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      const line = next.dialogue[edit.index];
      shiftWords(line.words, edit.start_frame - line.start_frame);
      line.start_frame = edit.start_frame;
      break;
    }
    case "trimDialogue": {
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      const line = next.dialogue[edit.index];
      shiftWords(line.words, edit.start_frame - line.start_frame);
      line.start_frame = edit.start_frame;
      line.duration_frames = edit.duration_frames;
      const end = line.start_frame + line.duration_frames;
      line.words = line.words.filter((w) => w.start_frame >= line.start_frame && w.end_frame <= end);
      break;
    }
    case "editDialogue": {
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      if (edit.text.trim().length === 0) throw new Error("dialogue text must not be empty");
      Object.assign(next.dialogue[edit.index], {
        text: edit.text,
        language: edit.language,
        emotion: edit.emotion,
      });
      break;
    }
    case "duplicateDialogue": {
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      const copy = JSON.parse(JSON.stringify(next.dialogue[edit.index])) as Project["dialogue"][number];
      shiftWords(copy.words, copy.duration_frames);
      copy.start_frame += copy.duration_frames;
      next.dialogue.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteDialogue":
      checkIndex(next.dialogue.length, edit.index, "dialogue line");
      next.dialogue.splice(edit.index, 1);
      break;
    case "moveCue": {
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      const cue = next.subtitle_cues[edit.index];
      const delta = edit.start_frame - cue.start_frame;
      cue.start_frame = edit.start_frame;
      cue.end_frame = Math.max(0, cue.end_frame + delta);
      shiftWords(cue.words, delta);
      break;
    }
    case "trimCue": {
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      const cue = next.subtitle_cues[edit.index];
      shiftWords(cue.words, edit.start_frame - cue.start_frame);
      cue.start_frame = edit.start_frame;
      cue.end_frame = edit.end_frame;
      break;
    }
    case "editCueText":
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      next.subtitle_cues[edit.index].text = edit.text;
      break;
    case "duplicateCue": {
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      const copy = JSON.parse(JSON.stringify(next.subtitle_cues[edit.index])) as Project["subtitle_cues"][number];
      const delta = copy.end_frame - copy.start_frame;
      copy.start_frame = copy.end_frame;
      copy.end_frame += delta;
      shiftWords(copy.words, delta);
      next.subtitle_cues.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteCue":
      checkIndex(next.subtitle_cues.length, edit.index, "subtitle cue");
      next.subtitle_cues.splice(edit.index, 1);
      break;
    case "moveLayer":
      checkIndex(next.layers.length, edit.index, "layer");
      next.layers[edit.index].start_frame = edit.start_frame;
      break;
    case "trimLayer":
      checkIndex(next.layers.length, edit.index, "layer");
      next.layers[edit.index].start_frame = edit.start_frame;
      next.layers[edit.index].duration_frames = edit.duration_frames;
      break;
    case "setLayer":
      checkIndex(next.layers.length, edit.index, "layer");
      next.layers[edit.index].opacity = edit.opacity;
      next.layers[edit.index].position = { x: edit.position_x, y: edit.position_y };
      break;
    case "splitLayer": {
      checkIndex(next.layers.length, edit.index, "layer");
      const layer = next.layers[edit.index];
      const end = layer.start_frame + layer.duration_frames;
      if (edit.at_frame <= layer.start_frame || edit.at_frame >= end) {
        throw new Error(`split frame ${edit.at_frame} must be inside layer ${layer.start_frame}..${end}`);
      }
      const second = {
        ...JSON.parse(JSON.stringify(layer)),
        id: uniqueId(`${layer.id}-b`, next),
        start_frame: edit.at_frame,
        duration_frames: end - edit.at_frame,
        fade_in_frames: 0,
      };
      layer.duration_frames = edit.at_frame - layer.start_frame;
      layer.fade_out_frames = 0;
      next.layers.splice(edit.index + 1, 0, second);
      break;
    }
    case "duplicateLayer": {
      checkIndex(next.layers.length, edit.index, "layer");
      const copy = JSON.parse(JSON.stringify(next.layers[edit.index])) as Project["layers"][number];
      copy.id = uniqueId(`${copy.id}-copy`, next);
      copy.start_frame += copy.duration_frames;
      next.layers.splice(edit.index + 1, 0, copy);
      break;
    }
    case "deleteLayer":
      checkIndex(next.layers.length, edit.index, "layer");
      next.layers.splice(edit.index, 1);
      break;
    case "setObjectTransform": {
      const object = next.objects.find((o) => o.id === edit.id);
      if (!object) throw new Error(`unknown object '${edit.id}'`);
      object.transform = edit.transform;
      break;
    }
    case "setObjectColor": {
      const object = next.objects.find((o) => o.id === edit.id);
      if (!object) throw new Error(`unknown object '${edit.id}'`);
      object.material.base_color = edit.color;
      break;
    }
    case "setCharacterTransform": {
      const character = next.characters.find((c) => c.id === edit.id);
      if (!character) throw new Error(`unknown character '${edit.id}'`);
      character.transform = edit.transform;
      character.root_motion = edit.root_motion;
      break;
    }
    case "setCamera":
      next.camera = edit.camera;
      break;
    case "setSubtitleStyle":
      if (next.format_version < 3) next.format_version = 3;
      next.subtitle_style = edit.style;
      break;
    case "setProjectSettings":
      next.name = edit.name;
      next.width = edit.width;
      next.height = edit.height;
      next.fps = edit.fps;
      next.duration_frames = edit.duration_frames;
      break;
  }
  return next;
}

/** Undo/redo history for demo mode (Tauri mode keeps history in Rust). */
export class History {
  private undoStack: Project[] = [];
  private redoStack: Project[] = [];
  constructor(private cap = 100) {}

  push(previous: Project): void {
    this.undoStack.push(previous);
    if (this.undoStack.length > this.cap) this.undoStack.shift();
    this.redoStack = [];
  }
  undo(current: Project): Project | null {
    const previous = this.undoStack.pop();
    if (!previous) return null;
    this.redoStack.push(current);
    return previous;
  }
  redo(current: Project): Project | null {
    const next = this.redoStack.pop();
    if (!next) return null;
    this.undoStack.push(current);
    return next;
  }
  get canUndo(): boolean {
    return this.undoStack.length > 0;
  }
  get canRedo(): boolean {
    return this.redoStack.length > 0;
  }
  clear(): void {
    this.undoStack = [];
    this.redoStack = [];
  }
}
