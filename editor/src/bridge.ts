import type { AssetInfo } from "./assets";
import type { Edit, InspectReport, PreviewFrame, RenderProfile, SessionState } from "./types";

export type { AssetInfo };

export interface RecentProject {
  path: string;
  name: string;
  last_opened_unix: number;
  exists: boolean;
}

export interface ImportOutcome {
  state: SessionState;
  asset: AssetInfo;
}

// Frontend bridge abstraction. In the Tauri app every operation
// goes through invoke() to rm-editor-bridge in Rust. In a plain
// browser there is no bridge: App runs demo mode with bundled
// data and the in-memory edit implementation in edits.ts.
//
// Format v4 (no bridge API change): SessionState.project may
// carry `scenes`, `sequence_transitions` (after_scene = index)
// and `assets`; entities carry `uid` (plus visible/locked/parent
// on objects/characters, groups inside scenes). apply_edit
// accepts the scene Edit variants plus inScene/byUid wrappers
// for entity edits; preview/export frames are global sequence
// frames. edits.ts mirrors the Rust semantics for demo mode.

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke: tauriInvoke } = await import("@tauri-apps/api/core");
  return tauriInvoke<T>(command, args);
}

export interface ExportOutcome {
  output: string;
  quality: string;
  adapter: { name: string; backend: string; device_type: string };
  probe: {
    path: string;
    duration_seconds: number;
    size_bytes: number;
    streams: { codec_type: string; codec_name: string }[];
  };
  validation_failures: string[];
}

export interface ExportProgress {
  stage: string;
  frame: number;
  total_frames: number;
  message: string;
}

export const bridge = {
  openProject: (path: string) => invoke<SessionState>("open_project", { path }),
  createProject: (path: string, name: string) =>
    invoke<SessionState>("create_project", { path, name }),
  saveProject: () => invoke<SessionState>("save_project"),
  saveProjectAs: (path: string) => invoke<SessionState>("save_project_as", { path }),
  applyEdit: (edit: Edit) => invoke<SessionState>("apply_edit", { edit }),
  undo: () => invoke<SessionState>("undo"),
  redo: () => invoke<SessionState>("redo"),
  validateProject: () => invoke<SessionState>("validate_project"),
  previewFrame: (frame: number, profile: RenderProfile | null = null) =>
    invoke<PreviewFrame>("preview_frame", {
      frame,
      profile,
      forceFallbackAdapter: false,
    }),
  // Wave 4: assets, autosave/recovery, recent projects.
  listAssets: () => invoke<AssetInfo[]>("list_assets"),
  importAsset: (source: string) =>
    invoke<ImportOutcome>("import_asset", { source }),
  relinkAsset: (assetPath: string, source: string) =>
    invoke<ImportOutcome>("relink_asset", { assetPath, source }),
  writeAutosave: () => invoke<string>("write_autosave"),
  restoreRecovery: () => invoke<SessionState>("restore_recovery"),
  discardRecovery: () => invoke<SessionState>("discard_recovery"),
  listRecent: () => invoke<RecentProject[]>("list_recent"),
  exportMp4: (output: string, quality: string) =>
    invoke<ExportOutcome>("export_mp4", { output, quality, forceFallbackAdapter: false }),
  inspectAsset: (path: string) => invoke<InspectReport>("inspect_asset", { path }),
  listExamples: (root: string) =>
    invoke<{ name: string; path: string }[]>("list_examples", { root }),

  /** Subscribe to export progress events; returns an unlisten fn. */
  async onExportProgress(handler: (progress: ExportProgress) => void): Promise<() => void> {
    const { listen } = await import("@tauri-apps/api/event");
    return listen<ExportProgress>("export-progress", (event) => handler(event.payload));
  },
};
