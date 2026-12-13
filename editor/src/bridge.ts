import type { AssetInfo } from "./assets";
import type {
  PluginInfo,
  ProjectDiff,
  ReviewComment,
  TemplateInfo,
} from "./collab";
import { DEMO_SCRIPT_MESSAGE } from "./script";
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

/** Wave 7: reply of the run_script Tauri command — the post-run
 * session state plus the RMScript outcome (snake_case, exactly
 * as serialized by Rust). With dry_run, state is unchanged and
 * edits_applied counts the edits that would apply. */
export interface ScriptOutcome {
  state: SessionState;
  output: unknown;
  logs: string[];
  edits_applied: number;
  dry_run: boolean;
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

// Raw rm-collab comment shape (snake_case, nested anchor/resolution).
interface RawComment {
  id: string;
  author: string;
  created_at: number;
  body: string;
  anchor?: {
    frame?: number;
    entity_uid?: string;
    range_start?: number;
    range_end?: number;
  };
  resolved?: { by: string; at: number } | null;
  replies?: { author: string; at: number; body: string }[];
  assignee?: string | null;
}

function mapComment(raw: RawComment): ReviewComment {
  return {
    id: raw.id,
    author: raw.author,
    createdAt: new Date(raw.created_at * 1000).toISOString(),
    body: raw.body,
    frame: raw.anchor?.frame ?? null,
    entityUid: raw.anchor?.entity_uid ?? null,
    rangeStart: raw.anchor?.range_start ?? null,
    rangeEnd: raw.anchor?.range_end ?? null,
    resolvedBy: raw.resolved?.by ?? null,
    resolvedAt: raw.resolved
      ? new Date(raw.resolved.at * 1000).toISOString()
      : null,
    replies: (raw.replies ?? []).map((r) => ({
      author: r.author,
      createdAt: new Date(r.at * 1000).toISOString(),
      body: r.body,
    })),
    assignee: raw.assignee ?? null,
  };
}

interface RawDiff {
  totals: { added: number; removed: number; changed: number };
  added: { kind: string; uid?: string; name: string }[];
  removed: { kind: string; uid?: string; name: string }[];
  changed: {
    kind: string;
    uid?: string;
    name: string;
    changes: { path: string }[];
  }[];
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

  // Wave 5: collaboration & ecosystem (comments/review, diff,
  // templates, plugins). The Rust side (rm-collab via
  // rm-editor-bridge) serializes its own shapes; the adapters
  // below map them onto the collab.ts contract. Demo mode uses
  // DemoCollab instead of these.
  listComments: async (): Promise<ReviewComment[]> => {
    const view = await invoke<{ comments: RawComment[] }>("comments_list", {
      status: null,
      author: null,
    });
    return view.comments.map(mapComment);
  },
  addComment: async (input: {
    author: string;
    body: string;
    frame: number | null;
    entityUid: string | null;
  }): Promise<ReviewComment> =>
    mapComment(
      await invoke<RawComment>("comment_add", {
        ...input,
        rangeStart: null,
        rangeEnd: null,
        assignee: null,
      }),
    ),
  replyComment: async (id: string, author: string, body: string) =>
    mapComment(await invoke<RawComment>("comment_reply", { id, author, body })),
  resolveComment: async (id: string, author: string, resolved: boolean) =>
    mapComment(
      resolved
        ? await invoke<RawComment>("comment_resolve", { id, author })
        : await invoke<RawComment>("comment_reopen", { id }),
    ),
  reviewReport: async (): Promise<string> =>
    (await invoke<{ markdown: string }>("review_report")).markdown,
  projectDiff: async (otherPath: string): Promise<ProjectDiff> => {
    const view = await invoke<{ diff: RawDiff }>("project_diff", { otherPath });
    const d = view.diff;
    return {
      summary: {
        added: d.totals.added,
        removed: d.totals.removed,
        changed: d.totals.changed,
      },
      changes: [
        ...d.added.map((e) => ({ ...e, change: "added" as const })),
        ...d.removed.map((e) => ({ ...e, change: "removed" as const })),
        ...d.changed.map((e) => ({
          kind: e.kind,
          uid: e.uid ?? null,
          name: e.name,
          change: "changed" as const,
          fields: e.changes.map((c) => c.path),
        })),
      ],
    };
  },
  listTemplates: () => invoke<TemplateInfo[]>("templates_list", { root: null }),
  instantiateTemplate: async (args: {
    id: string;
    dest: string;
    variables: Record<string, string>;
  }): Promise<{ path: string }> => {
    const outcome = await invoke<{ dest: string }>("template_instantiate", {
      templateId: args.id,
      dest: args.dest,
      variables: args.variables,
      root: null,
    });
    return { path: outcome.dest };
  },
  listPlugins: async (): Promise<PluginInfo[]> => {
    const discovery = await invoke<{ plugins: PluginInfo[] }>("plugins_list");
    return discovery.plugins;
  },
  runPlugin: async (
    id: string,
    args: Record<string, unknown> = {},
  ): Promise<{ output: string | Record<string, unknown> }> => {
    const outcome = await invoke<{ result: unknown; denied_calls: unknown[] }>(
      "plugin_run",
      { pluginId: id, args, timeoutSeconds: null },
    );
    const output =
      typeof outcome.result === "string"
        ? outcome.result
        : (outcome.result as Record<string, unknown>);
    return { output };
  },

  // Wave 7: RMScript. Execution lives in Rust
  // (EditorSession::run_script); the browser demo has no script
  // engine, so it throws a clearly-labelled message instead of
  // simulating a run. Script errors reject with the Rust
  // EditorError Display string (line/col span included).
  runScript: async (source: string, dryRun: boolean): Promise<ScriptOutcome> => {
    if (!isTauri()) throw new Error(DEMO_SCRIPT_MESSAGE);
    return invoke<ScriptOutcome>("run_script", { source, dryRun });
  },

  // Phase C pack commands: dispatch one cmdpack_* session
  // command through the Tauri shell's rm-session manager
  // (capability/confirm gates + effect-plan recording apply).
  // Demo mode has no session: callers must not fake a result,
  // so this throws a labelled message like runScript does.
  packCommand: async (
    command: string,
    args: Record<string, unknown> = {},
  ): Promise<Record<string, unknown>> => {
    if (!isTauri()) {
      throw new Error(
        "Demo mode: pack commands need the Tauri session; panels are read-only previews here.",
      );
    }
    return invoke<Record<string, unknown>>("pack_command", { command, args });
  },

  /** Subscribe to export progress events; returns an unlisten fn. */
  async onExportProgress(handler: (progress: ExportProgress) => void): Promise<() => void> {
    const { listen } = await import("@tauri-apps/api/event");
    return listen<ExportProgress>("export-progress", (event) => handler(event.payload));
  },
};
