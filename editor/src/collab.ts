// Wave 5 collaboration & ecosystem: pure logic + demo-mode
// fallbacks for review comments, project diff, templates and
// plugins. The Tauri bridge (bridge.ts) talks to the Rust
// commands of the same names; in a plain browser App uses
// DemoCollab, an in-memory stand-in with sample data, clearly
// labelled DEMO in the UI like the other demo surfaces.
//
// Bridge contract (camelCase fields/args):
//   comments_list() -> ReviewComment[]
//   comment_add({author, body, frame, entityUid}) -> ReviewComment
//   comment_reply({id, author, body}) -> ReviewComment
//   comment_resolve({id, author, resolved}) -> ReviewComment
//   review_report() -> string (markdown)
//   project_diff({otherPath}) -> ProjectDiff
//   templates_list() -> TemplateInfo[]
//   template_instantiate({id, dest, variables}) -> {path}
//   plugins_list() -> PluginInfo[]
//   plugin_run({id, args}) -> {output: string | object}

export interface CommentReply {
  author: string;
  createdAt: string;
  body: string;
}

export interface ReviewComment {
  id: string;
  author: string;
  createdAt: string;
  body: string;
  /** Global sequence frame the comment is pinned to. */
  frame?: number | null;
  entityUid?: string | null;
  rangeStart?: number | null;
  rangeEnd?: number | null;
  resolvedBy?: string | null;
  resolvedAt?: string | null;
  replies: CommentReply[];
  assignee?: string | null;
}

export type DiffChangeKind = "added" | "removed" | "changed";

export interface DiffChange {
  kind: string;
  uid?: string | null;
  name: string;
  change: DiffChangeKind;
  fields?: string[];
}

export interface ProjectDiff {
  summary: { added: number; removed: number; changed: number };
  changes: DiffChange[];
}

export interface TemplateVariable {
  name: string;
  default: string;
  description: string;
}

export interface TemplateInfo {
  id: string;
  name: string;
  description: string;
  license: string;
  variables: TemplateVariable[];
}

export interface PluginInfo {
  id: string;
  name: string;
  version: string;
  capabilities: string[];
  enabled: boolean;
}

// ---- Comments: grouping, counts, jump targets ----------------------

export function isResolved(comment: ReviewComment): boolean {
  return Boolean(comment.resolvedAt || comment.resolvedBy);
}

/** Frame a click on the comment should seek to, or null when the
 * comment is not pinned to the timeline. Range comments jump to
 * their start. Result is clamped into [0, totalFrames - 1]. */
export function commentJumpFrame(
  comment: ReviewComment,
  totalFrames: number,
): number | null {
  const frame = comment.frame ?? comment.rangeStart ?? null;
  if (frame === null || !Number.isFinite(frame)) return null;
  const max = Math.max(0, totalFrames - 1);
  return Math.max(0, Math.min(max, Math.round(frame)));
}

function commentSortKey(comment: ReviewComment): [number, string] {
  // Pinned comments first in timeline order; unpinned last,
  // each group chronological by creation time.
  const frame = comment.frame ?? comment.rangeStart ?? null;
  return [frame === null ? Number.MAX_SAFE_INTEGER : frame, comment.createdAt];
}

export function groupComments(comments: ReviewComment[]): {
  open: ReviewComment[];
  resolved: ReviewComment[];
} {
  const sorted = [...comments].sort((a, b) => {
    const [fa, ca] = commentSortKey(a);
    const [fb, cb] = commentSortKey(b);
    return fa - fb || ca.localeCompare(cb);
  });
  return {
    open: sorted.filter((c) => !isResolved(c)),
    resolved: sorted.filter((c) => isResolved(c)),
  };
}

export function openCommentCount(comments: ReviewComment[]): number {
  return comments.filter((c) => !isResolved(c)).length;
}

/** Replace a comment by id (bridge returns the updated comment),
 * appending when it is new (comment_add). */
export function upsertComment(
  comments: ReviewComment[],
  updated: ReviewComment,
): ReviewComment[] {
  const index = comments.findIndex((c) => c.id === updated.id);
  if (index < 0) return [...comments, updated];
  return comments.map((c, i) => (i === index ? updated : c));
}

// ---- Author name persistence ----------------------------------------

const AUTHOR_STORAGE_KEY = "rustmotion-author";

export interface KeyValueStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

function defaultStorage(): KeyValueStorage | null {
  try {
    return typeof localStorage !== "undefined" ? localStorage : null;
  } catch {
    return null;
  }
}

export function loadAuthor(storage: KeyValueStorage | null = defaultStorage()): string {
  try {
    return storage?.getItem(AUTHOR_STORAGE_KEY)?.trim() || "Reviewer";
  } catch {
    return "Reviewer";
  }
}

export function saveAuthor(
  author: string,
  storage: KeyValueStorage | null = defaultStorage(),
): void {
  try {
    storage?.setItem(AUTHOR_STORAGE_KEY, author);
  } catch {
    // Private mode / no storage: author just won't persist.
  }
}

// ---- Review report (markdown; mirrors review_report()) --------------

export function reviewReportMarkdown(
  comments: ReviewComment[],
  projectName: string,
): string {
  const { open, resolved } = groupComments(comments);
  const lines: string[] = [
    `# Review report — ${projectName}`,
    "",
    `${open.length} open · ${resolved.length} resolved · ${comments.length} total`,
    "",
  ];
  const section = (title: string, list: ReviewComment[]) => {
    lines.push(`## ${title}`, "");
    if (list.length === 0) lines.push("_None._", "");
    for (const comment of list) {
      const where =
        comment.frame !== null && comment.frame !== undefined
          ? `frame ${comment.frame}`
          : comment.rangeStart !== null && comment.rangeStart !== undefined
            ? `frames ${comment.rangeStart}..${comment.rangeEnd ?? comment.rangeStart}`
            : "project";
      lines.push(`- [${where}] **${comment.author}**: ${comment.body}`);
      if (comment.assignee) lines.push(`  - assignee: ${comment.assignee}`);
      if (isResolved(comment)) {
        lines.push(`  - resolved by ${comment.resolvedBy ?? "?"}`);
      }
      for (const reply of comment.replies) {
        lines.push(`  - reply **${reply.author}**: ${reply.body}`);
      }
    }
    lines.push("");
  };
  section("Open", open);
  section("Resolved", resolved);
  return lines.join("\n");
}

// ---- Diff grouping ----------------------------------------------------

export interface DiffGroup {
  kind: string;
  changes: DiffChange[];
}

const CHANGE_ORDER: Record<DiffChangeKind, number> = {
  added: 0,
  removed: 1,
  changed: 2,
};

/** Group diff changes by entity kind (alphabetical), each group
 * ordered added → removed → changed, then by name. */
export function groupDiffChanges(diff: ProjectDiff): DiffGroup[] {
  const byKind = new Map<string, DiffChange[]>();
  for (const change of diff.changes) {
    const list = byKind.get(change.kind) ?? [];
    list.push(change);
    byKind.set(change.kind, list);
  }
  return [...byKind.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([kind, changes]) => ({
      kind,
      changes: [...changes].sort(
        (a, b) =>
          CHANGE_ORDER[a.change] - CHANGE_ORDER[b.change] ||
          a.name.localeCompare(b.name),
      ),
    }));
}

export function diffChangeSymbol(change: DiffChangeKind): string {
  return change === "added" ? "+" : change === "removed" ? "−" : "~";
}

// ---- Template variable form ------------------------------------------

export type TemplateFormValues = Record<string, string>;

export function initialTemplateValues(template: TemplateInfo): TemplateFormValues {
  const values: TemplateFormValues = {};
  for (const variable of template.variables) values[variable.name] = variable.default;
  return values;
}

export function setTemplateValue(
  values: TemplateFormValues,
  name: string,
  value: string,
): TemplateFormValues {
  return { ...values, [name]: value };
}

/** Validation errors for the instantiate form; empty = ready.
 * Every declared variable must be non-empty (defaults prefill
 * them) and a destination path is required. */
export function validateTemplateForm(
  template: TemplateInfo,
  values: TemplateFormValues,
  dest: string,
): string[] {
  const errors: string[] = [];
  if (dest.trim() === "") errors.push("Destination path is required.");
  for (const variable of template.variables) {
    if ((values[variable.name] ?? "").trim() === "") {
      errors.push(`Variable "${variable.name}" must not be empty.`);
    }
  }
  return errors;
}

/** Args for template_instantiate: only the template's declared
 * variables, trimmed, so stale form state never leaks through. */
export function templateInstantiateArgs(
  template: TemplateInfo,
  values: TemplateFormValues,
  dest: string,
): { id: string; dest: string; variables: Record<string, string> } {
  const variables: Record<string, string> = {};
  for (const variable of template.variables) {
    variables[variable.name] = (values[variable.name] ?? variable.default).trim();
  }
  return { id: template.id, dest: dest.trim(), variables };
}

// ---- Plugin output -----------------------------------------------------

export function formatPluginOutput(output: unknown): string {
  if (typeof output === "string") return output;
  try {
    return JSON.stringify(output, null, 2);
  } catch {
    return String(output);
  }
}

// ---- Demo-mode fallbacks ------------------------------------------------
// Sample data for the plain-browser demo. Everything here is
// in-memory only; the UI labels it DEMO. Timestamps are fixed so
// the CI screenshot is deterministic.

export function demoComments(): ReviewComment[] {
  return [
    {
      id: "demo-comment-1",
      author: "Nusrat",
      createdAt: "2026-12-12T10:15:00.000Z",
      body: "শিয়ালের লাফটা এখানে একটু ধীর লাগছে — গতি বাড়ানো যায়?",
      frame: 50,
      entityUid: "act-2",
      replies: [
        {
          author: "Turja",
          createdAt: "2026-12-12T10:40:00.000Z",
          body: "হ্যাঁ, Walk ক্লিপের speed 1.2 করে দেখছি।",
        },
      ],
      assignee: "Turja",
    },
    {
      id: "demo-comment-2",
      author: "Turja",
      createdAt: "2026-12-12T11:02:00.000Z",
      body: "Lower-third title overlaps the fox here; move it down a touch.",
      frame: 114,
      entityUid: "layer-lower-third",
      replies: [],
      assignee: null,
    },
    {
      id: "demo-comment-3",
      author: "Nusrat",
      createdAt: "2026-12-11T16:20:00.000Z",
      body: "Title fade-in is smooth now. Ship it.",
      frame: 12,
      entityUid: "layer-title",
      resolvedBy: "Turja",
      resolvedAt: "2026-12-11T17:05:00.000Z",
      replies: [],
      assignee: null,
    },
  ];
}

export function demoDiff(otherPath: string): ProjectDiff {
  void otherPath; // Demo diff is the same sample for any path.
  const changes: DiffChange[] = [
    { kind: "dialogue", uid: "dlg-2", name: "ক্ষমা করো…", change: "changed", fields: ["start_frame", "text"] },
    { kind: "action", uid: "act-3", name: "Run (fox)", change: "changed", fields: ["speed"] },
    { kind: "layer", uid: "layer-badge", name: "badge", change: "removed" },
    { kind: "marker", uid: "marker-climax", name: "Climax", change: "added" },
    { kind: "scene", uid: "scene-fox-1", name: "Scene 1", change: "changed", fields: ["duration_frames"] },
  ];
  return {
    summary: {
      added: changes.filter((c) => c.change === "added").length,
      removed: changes.filter((c) => c.change === "removed").length,
      changed: changes.filter((c) => c.change === "changed").length,
    },
    changes,
  };
}

export function demoTemplates(): TemplateInfo[] {
  return [
    {
      id: "dialogue-short",
      name: "Dialogue short (9:16)",
      description: "Two-character dialogue scene with Bangla subtitles, title and lower-third.",
      license: "MIT",
      variables: [
        { name: "title", default: "আমার গল্প", description: "Opening title text" },
        { name: "character", default: "fox", description: "Main character id" },
        { name: "fps", default: "30", description: "Frames per second" },
      ],
    },
    {
      id: "product-spot",
      name: "Product spot (16:9)",
      description: "Orbiting camera around a product with price lower-third and end card.",
      license: "MIT",
      variables: [
        { name: "product", default: "Lantern", description: "Product name" },
        { name: "price", default: "৳999", description: "Price shown on the end card" },
      ],
    },
    {
      id: "blank-scene",
      name: "Blank scene",
      description: "One empty scene with lights, camera and a ground plane.",
      license: "CC0-1.0",
      variables: [
        { name: "name", default: "untitled", description: "Project name" },
      ],
    },
  ];
}

export function demoPlugins(): PluginInfo[] {
  return [
    {
      id: "subtitle-lint",
      name: "Subtitle lint",
      version: "0.1.0",
      capabilities: ["read-project", "report"],
      enabled: true,
    },
  ];
}

/** In-memory demo implementation of the collab bridge contract. */
export class DemoCollab {
  private comments: ReviewComment[] = demoComments();
  private seq = 0;

  constructor(private now: () => string = () => new Date().toISOString()) {}

  listComments(): ReviewComment[] {
    return this.comments.map((c) => ({ ...c, replies: [...c.replies] }));
  }

  addComment(input: {
    author: string;
    body: string;
    frame: number | null;
    entityUid: string | null;
  }): ReviewComment {
    if (input.body.trim() === "") throw new Error("Comment body must not be empty.");
    const comment: ReviewComment = {
      id: `demo-comment-${++this.seq + 100}`,
      author: input.author.trim() || "Reviewer",
      createdAt: this.now(),
      body: input.body.trim(),
      frame: input.frame,
      entityUid: input.entityUid,
      replies: [],
      assignee: null,
    };
    this.comments = [...this.comments, comment];
    return comment;
  }

  reply(id: string, author: string, body: string): ReviewComment {
    if (body.trim() === "") throw new Error("Reply body must not be empty.");
    const comment = this.mustFind(id);
    comment.replies = [
      ...comment.replies,
      { author: author.trim() || "Reviewer", createdAt: this.now(), body: body.trim() },
    ];
    return { ...comment, replies: [...comment.replies] };
  }

  resolve(id: string, author: string, resolved: boolean): ReviewComment {
    const comment = this.mustFind(id);
    comment.resolvedBy = resolved ? author.trim() || "Reviewer" : null;
    comment.resolvedAt = resolved ? this.now() : null;
    return { ...comment, replies: [...comment.replies] };
  }

  reviewReport(projectName: string): string {
    return reviewReportMarkdown(this.comments, projectName);
  }

  diff(otherPath: string): ProjectDiff {
    if (otherPath.trim() === "") throw new Error("Other project path is required.");
    return demoDiff(otherPath);
  }

  listTemplates(): TemplateInfo[] {
    return demoTemplates();
  }

  instantiate(args: {
    id: string;
    dest: string;
    variables: Record<string, string>;
  }): { path: string } {
    const template = demoTemplates().find((t) => t.id === args.id);
    if (!template) throw new Error(`Unknown template "${args.id}".`);
    const errors = validateTemplateForm(template, args.variables, args.dest);
    if (errors.length > 0) throw new Error(errors.join(" "));
    return { path: args.dest.trim() };
  }

  listPlugins(): PluginInfo[] {
    return demoPlugins();
  }

  runPlugin(id: string): { output: string } {
    const plugin = demoPlugins().find((p) => p.id === id);
    if (!plugin) throw new Error(`Unknown plugin "${id}".`);
    if (!plugin.enabled) throw new Error(`Plugin "${id}" is disabled.`);
    return {
      output:
        "DEMO subtitle-lint: 4 dialogue lines checked, 0 cues over 42 chars, " +
        "1 line without karaoke words (dlg-2).",
    };
  }

  private mustFind(id: string): ReviewComment {
    const comment = this.comments.find((c) => c.id === id);
    if (!comment) throw new Error(`Unknown comment "${id}".`);
    return comment;
  }
}
