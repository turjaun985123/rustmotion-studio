import { describe, expect, it } from "vitest";
import {
  DemoCollab,
  commentJumpFrame,
  demoComments,
  demoDiff,
  demoPlugins,
  demoTemplates,
  diffChangeSymbol,
  formatPluginOutput,
  groupComments,
  groupDiffChanges,
  initialTemplateValues,
  isResolved,
  loadAuthor,
  openCommentCount,
  reviewReportMarkdown,
  saveAuthor,
  setTemplateValue,
  templateInstantiateArgs,
  upsertComment,
  validateTemplateForm,
  type ReviewComment,
} from "./collab";
import { demoProject } from "./demoProject";
import { applyEditDemo, History } from "./edits";
import { EditorStore, reviewModeBlocks } from "./store";

function comment(patch: Partial<ReviewComment>): ReviewComment {
  return {
    id: "c1",
    author: "A",
    createdAt: "2026-12-12T10:00:00.000Z",
    body: "body",
    replies: [],
    ...patch,
  };
}

describe("comment grouping / jump logic", () => {
  it("groups open vs resolved, pinned first in frame order", () => {
    const comments = [
      comment({ id: "late", frame: 200 }),
      comment({ id: "early", frame: 20 }),
      comment({ id: "unpinned", frame: null }),
      comment({ id: "done", frame: 5, resolvedBy: "B", resolvedAt: "2026-12-12T11:00:00.000Z" }),
      comment({ id: "range", frame: null, rangeStart: 90, rangeEnd: 120 }),
    ];
    const { open, resolved } = groupComments(comments);
    expect(open.map((c) => c.id)).toEqual(["early", "range", "late", "unpinned"]);
    expect(resolved.map((c) => c.id)).toEqual(["done"]);
    expect(openCommentCount(comments)).toBe(4);
    expect(isResolved(comments[3])).toBe(true);
    expect(isResolved(comments[0])).toBe(false);
  });

  it("jump frame uses frame, falls back to range start, clamps", () => {
    expect(commentJumpFrame(comment({ frame: 50 }), 360)).toBe(50);
    expect(commentJumpFrame(comment({ frame: null, rangeStart: 90 }), 360)).toBe(90);
    expect(commentJumpFrame(comment({ frame: 9999 }), 360)).toBe(359);
    expect(commentJumpFrame(comment({ frame: -5 }), 360)).toBe(0);
    expect(commentJumpFrame(comment({ frame: null }), 360)).toBeNull();
  });

  it("upsert replaces by id and appends new comments", () => {
    const list = [comment({ id: "a" }), comment({ id: "b" })];
    const replaced = upsertComment(list, comment({ id: "a", body: "edited" }));
    expect(replaced.map((c) => c.body)).toEqual(["edited", "body"]);
    const appended = upsertComment(list, comment({ id: "c" }));
    expect(appended.map((c) => c.id)).toEqual(["a", "b", "c"]);
  });

  it("demo comments include a Bangla open comment and a resolved one", () => {
    const comments = demoComments();
    const { open, resolved } = groupComments(comments);
    expect(open.length).toBe(2);
    expect(resolved.length).toBe(1);
    expect(open.some((c) => /[\u0980-\u09FF]/.test(c.body))).toBe(true);
    expect(open[0].assignee).toBeTruthy();
    expect(open[0].replies.length).toBeGreaterThan(0);
  });

  it("review report markdown covers open/resolved/replies", () => {
    const report = reviewReportMarkdown(demoComments(), "fox-dialogue");
    expect(report).toContain("# Review report — fox-dialogue");
    expect(report).toContain("2 open · 1 resolved");
    expect(report).toContain("frame 50");
    expect(report).toContain("reply **Turja**");
    expect(report).toContain("resolved by Turja");
  });
});

describe("review-mode guard (store dispatch)", () => {
  function demoStore() {
    const history = new History();
    return new EditorStore(
      demoProject,
      {
        applyEdit: async (edit, state) => {
          const next = applyEditDemo(state.project, edit);
          history.push(state.project);
          return {
            project: next,
            dirty: true,
            canUndo: history.canUndo,
            canRedo: history.canRedo,
          };
        },
        undo: async (state) => {
          const previous = history.undo(state.project);
          return previous
            ? { project: previous, dirty: true, canUndo: history.canUndo, canRedo: history.canRedo }
            : null;
        },
        redo: async () => null,
      },
      () => 1000,
    );
  }

  it("blocks edit/undo/redo but allows navigation", async () => {
    const store = demoStore();
    const marker = {
      type: "addMarker",
      name: "Before",
      frame: 10,
      color: { r: 1, g: 0, b: 0, a: 1 },
    } as const;
    await store.dispatch({ type: "edit", edit: marker });
    expect(store.getState().project.markers?.some((m) => m.name === "Before")).toBe(true);
    const revision = store.getState().revision;

    await store.dispatch({ type: "setReviewMode", enabled: true });
    expect(store.getState().reviewMode).toBe(true);

    await store.dispatch({
      type: "edit",
      edit: { ...marker, name: "During review" },
    });
    await store.dispatch({ type: "undo" });
    await store.dispatch({ type: "redo" });
    const locked = store.getState();
    expect(locked.project.markers?.some((m) => m.name === "During review")).toBe(false);
    expect(locked.project.markers?.some((m) => m.name === "Before")).toBe(true);
    expect(locked.revision).toBe(revision);
    expect(
      locked.events.filter((e) => e.summary.includes("Blocked")).length,
    ).toBe(3);

    // Navigation and playback still work in review mode.
    await store.dispatch({ type: "seek", frame: 114 });
    await store.dispatch({ type: "step", delta: 1, totalFrames: 360 });
    await store.dispatch({ type: "select", selection: { kind: "lights" } });
    await store.dispatch({ type: "play" });
    expect(store.getState().playhead).toBe(115);
    expect(store.getState().playing).toBe(true);

    await store.dispatch({ type: "setReviewMode", enabled: false });
    await store.dispatch({ type: "edit", edit: { ...marker, name: "After" } });
    expect(store.getState().project.markers?.some((m) => m.name === "After")).toBe(true);
  });

  it("reviewModeBlocks only covers mutations", () => {
    expect(reviewModeBlocks({ type: "edit", edit: { type: "deleteMarker", index: 0 } })).toBe(true);
    expect(reviewModeBlocks({ type: "undo" })).toBe(true);
    expect(reviewModeBlocks({ type: "seek", frame: 1 })).toBe(false);
    expect(reviewModeBlocks({ type: "setReviewMode", enabled: false })).toBe(false);
  });
});

describe("diff grouping", () => {
  it("groups by kind alphabetically, added→removed→changed, then name", () => {
    const groups = groupDiffChanges(demoDiff("other"));
    expect(groups.map((g) => g.kind)).toEqual([
      "action",
      "dialogue",
      "layer",
      "marker",
      "scene",
    ]);
    const mixed = groupDiffChanges({
      summary: { added: 1, removed: 1, changed: 1 },
      changes: [
        { kind: "layer", name: "z", change: "changed" },
        { kind: "layer", name: "a", change: "changed" },
        { kind: "layer", name: "m", change: "removed" },
        { kind: "layer", name: "b", change: "added" },
      ],
    });
    expect(mixed[0].changes.map((c) => c.name)).toEqual(["b", "m", "a", "z"]);
    expect(diffChangeSymbol("added")).toBe("+");
    expect(diffChangeSymbol("removed")).toBe("−");
    expect(diffChangeSymbol("changed")).toBe("~");
  });

  it("demo diff summary matches its changes", () => {
    const diff = demoDiff("anywhere");
    expect(diff.summary).toEqual({ added: 1, removed: 1, changed: 3 });
    expect(diff.changes).toHaveLength(5);
  });
});

describe("template variable form state", () => {
  it("prefills defaults, updates immutably, validates, builds args", () => {
    const template = demoTemplates()[0];
    const initial = initialTemplateValues(template);
    expect(initial).toEqual({ title: "আমার গল্প", character: "fox", fps: "30" });
    const edited = setTemplateValue(initial, "title", "  নতুন গল্প  ");
    expect(edited.title).toBe("  নতুন গল্প  ");
    expect(initial.title).toBe("আমার গল্প");

    expect(validateTemplateForm(template, edited, "projects/x")).toEqual([]);
    expect(validateTemplateForm(template, edited, "  ")).toHaveLength(1);
    expect(
      validateTemplateForm(template, setTemplateValue(edited, "fps", ""), "projects/x"),
    ).toEqual(['Variable "fps" must not be empty.']);

    const args = templateInstantiateArgs(
      template,
      { ...edited, stale: "leak" },
      " projects/x ",
    );
    expect(args).toEqual({
      id: "dialogue-short",
      dest: "projects/x",
      variables: { title: "নতুন গল্প", character: "fox", fps: "30" },
    });
  });

  it("demo has 3 templates with licenses and variables", () => {
    const templates = demoTemplates();
    expect(templates).toHaveLength(3);
    for (const template of templates) {
      expect(template.license.length).toBeGreaterThan(0);
      expect(template.variables.length).toBeGreaterThan(0);
    }
  });
});

describe("demo fallbacks (DemoCollab)", () => {
  it("comment add/reply/resolve/reopen round-trip", () => {
    const demo = new DemoCollab(() => "2026-12-13T00:00:00.000Z");
    const created = demo.addComment({
      author: "Nusrat",
      body: "  এখানে থামুন  ",
      frame: 190,
      entityUid: "act-3",
    });
    expect(created.body).toBe("এখানে থামুন");
    expect(created.frame).toBe(190);
    expect(demo.listComments().some((c) => c.id === created.id)).toBe(true);

    const replied = demo.reply(created.id, "Turja", "ঠিক আছে");
    expect(replied.replies).toHaveLength(1);

    const resolved = demo.resolve(created.id, "Turja", true);
    expect(isResolved(resolved)).toBe(true);
    expect(resolved.resolvedBy).toBe("Turja");
    const reopened = demo.resolve(created.id, "Turja", false);
    expect(isResolved(reopened)).toBe(false);
    expect(reopened.resolvedBy).toBeNull();

    expect(() =>
      demo.addComment({ author: "x", body: " ", frame: null, entityUid: null }),
    ).toThrow("must not be empty");
    expect(() => demo.reply("nope", "x", "hi")).toThrow("Unknown comment");
  });

  it("diff/templates/plugins demo behaviour + errors", () => {
    const demo = new DemoCollab();
    expect(demo.diff("other").summary.changed).toBe(3);
    expect(() => demo.diff(" ")).toThrow("required");
    expect(demo.listTemplates()).toHaveLength(3);
    expect(
      demo.instantiate({
        id: "blank-scene",
        dest: "projects/new",
        variables: { name: "new" },
      }),
    ).toEqual({ path: "projects/new" });
    expect(() =>
      demo.instantiate({ id: "nope", dest: "x", variables: {} }),
    ).toThrow("Unknown template");
    expect(demo.listPlugins()).toHaveLength(1);
    expect(demoPlugins()[0].enabled).toBe(true);
    expect(demo.runPlugin("subtitle-lint").output).toContain("DEMO");
    expect(() => demo.runPlugin("nope")).toThrow("Unknown plugin");
    expect(demo.reviewReport("fox-dialogue")).toContain("fox-dialogue");
  });

  it("author persistence round-trips through injected storage", () => {
    const map = new Map<string, string>();
    const storage = {
      getItem: (key: string) => map.get(key) ?? null,
      setItem: (key: string, value: string) => void map.set(key, value),
    };
    expect(loadAuthor(storage)).toBe("Reviewer");
    saveAuthor("Nusrat", storage);
    expect(loadAuthor(storage)).toBe("Nusrat");
    expect(loadAuthor(null)).toBe("Reviewer");
  });

  it("plugin output formatting handles string and object", () => {
    expect(formatPluginOutput("plain")).toBe("plain");
    expect(formatPluginOutput({ ok: true })).toContain('"ok": true');
  });
});
