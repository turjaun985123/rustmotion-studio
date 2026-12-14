// Browser editor mode (RM-1667): scene tree + basic editing
// over project JSON, re-rendered through the web runtime.
//
// The editor edits the project *document* (the same JSON the
// runtime's load_project command accepts), never runtime
// internals: an edit produces a new project object, the
// session reloads it into the runtime and re-seeks the
// current frame, so the viewport always shows the real
// evaluated scene. Tree/edit logic is pure and node-tested;
// web/editor.html is the static shell (no build step — the
// web package ships plain ES modules + HTML).

const COLLECTIONS = ["objects", "characters", "layers"];

/** Editable property paths on a scene node, with value kinds. */
export const EDITABLE_PROPERTIES = Object.freeze([
  "transform.position.x",
  "transform.position.y",
  "transform.position.z",
  "transform.rotation_euler_deg.x",
  "transform.rotation_euler_deg.y",
  "transform.rotation_euler_deg.z",
  "transform.scale.x",
  "transform.scale.y",
  "transform.scale.z",
  "material.base_color.r",
  "material.base_color.g",
  "material.base_color.b",
  "material.base_color.a",
  "visible",
]);

const PATH_PATTERN =
  /^(?:scenes\[(\d+)\]\.)?(objects|characters|layers)\[(\d+)\]$/;

export class EditorError extends Error {
  constructor(code, message) {
    super(message);
    this.name = "EditorError";
    this.code = code;
  }
}

function nodeLabel(item, kind, index) {
  return item.id || item.name || kind + " " + index;
}

function collectionNodes(items, kind, prefix) {
  if (!Array.isArray(items)) return [];
  return items.map((item, index) => ({
    path: prefix + kind + "[" + index + "]",
    id: item.id || null,
    label: nodeLabel(item, kind, index),
    kind,
    children: [],
  }));
}

/**
 * Scene tree for a project document: one root per scene
 * (multi-scene projects) or a single root (single-scene
 * form), each holding objects / characters / layers in
 * document order. Paths are stable addresses applyEdit and
 * getNode accept, e.g. "objects[0]" or
 * "scenes[1].characters[2]".
 */
export function buildSceneTree(project) {
  if (!project || typeof project !== "object") {
    throw new EditorError("EDITOR_BAD_PROJECT", "project must be an object");
  }
  const roots = [];
  if (Array.isArray(project.scenes) && project.scenes.length > 0) {
    project.scenes.forEach((scene, sceneIndex) => {
      const prefix = "scenes[" + sceneIndex + "].";
      const children = COLLECTIONS.flatMap((kind) =>
        collectionNodes(scene[kind], kind, prefix)
      );
      roots.push({
        path: "scenes[" + sceneIndex + "]",
        id: scene.id || null,
        label: scene.name || scene.id || "scene " + sceneIndex,
        kind: "scene",
        children,
      });
    });
  } else {
    roots.push({
      path: "",
      id: null,
      label: project.name || "project",
      kind: "project",
      children: COLLECTIONS.flatMap((kind) =>
        collectionNodes(project[kind], kind, "")
      ),
    });
  }
  return roots;
}

/** Resolve a tree path to the project node it addresses. */
export function getNode(project, path) {
  const match = PATH_PATTERN.exec(path || "");
  if (!match) {
    throw new EditorError("EDITOR_BAD_PATH", "unrecognized node path '" + path + "'");
  }
  const [, sceneIndex, kind, index] = match;
  const container =
    sceneIndex === undefined ? project : (project.scenes || [])[Number(sceneIndex)];
  const node = container && Array.isArray(container[kind])
    ? container[kind][Number(index)]
    : undefined;
  if (!node) {
    throw new EditorError("EDITOR_NODE_NOT_FOUND", "no node at '" + path + "'");
  }
  return node;
}

function readProperty(node, property) {
  return property
    .split(".")
    .reduce((value, key) => (value == null ? undefined : value[key]), node);
}

/**
 * Current editable values for a node: every whitelisted
 * property that exists on the node (transform defaults are
 * materialized by the core on load, so a sparse document may
 * legitimately lack some until first edit).
 */
export function editableValues(project, path) {
  const node = getNode(project, path);
  const values = {};
  for (const property of EDITABLE_PROPERTIES) {
    const value = readProperty(node, property);
    if (value !== undefined) values[property] = value;
  }
  return values;
}

/**
 * Apply one property edit, returning a NEW project document
 * (the input is not mutated). Only whitelisted properties;
 * numeric properties need finite numbers, `visible` a
 * boolean. Missing intermediate objects (e.g. a sparse
 * transform) are created with core-matching defaults.
 */
export function applyEdit(project, path, property, value) {
  if (!EDITABLE_PROPERTIES.includes(property)) {
    throw new EditorError(
      "EDITOR_PROPERTY_NOT_EDITABLE",
      "property '" + property + "' is not editable in the browser editor"
    );
  }
  if (property === "visible") {
    if (typeof value !== "boolean") {
      throw new EditorError("EDITOR_BAD_VALUE", "visible must be a boolean");
    }
  } else if (!Number.isFinite(value)) {
    throw new EditorError(
      "EDITOR_BAD_VALUE",
      property + " must be a finite number, got " + value
    );
  }
  const next = JSON.parse(JSON.stringify(project));
  const node = getNode(next, path);
  const keys = property.split(".");
  let target = node;
  for (const key of keys.slice(0, -1)) {
    if (!target[key] || typeof target[key] !== "object") target[key] = {};
    target = target[key];
  }
  target[keys[keys.length - 1]] = value;
  return next;
}

/**
 * Editor session binding a runtime (createRuntime /
 * createWorkerRuntime surface: loadProject + seek) to a
 * project document. Selection is editor state; edits reload
 * the document and re-render the current frame.
 */
export function createEditorSession({ runtime, project, frame = 0 } = {}) {
  if (!runtime || typeof runtime.loadProject !== "function" || typeof runtime.seek !== "function") {
    throw new EditorError(
      "EDITOR_BAD_RUNTIME",
      "editor session needs a runtime with loadProject() and seek()"
    );
  }
  const session = {
    runtime,
    project,
    frame,
    selectedPath: null,
    tree() {
      return buildSceneTree(session.project);
    },
    select(path) {
      getNode(session.project, path); // throws on a stale path
      session.selectedPath = path;
      return editableValues(session.project, path);
    },
    async load() {
      const info = await runtime.loadProject(session.project);
      await runtime.seek(session.frame);
      return info;
    },
    async edit(property, value) {
      if (!session.selectedPath) {
        throw new EditorError("EDITOR_NO_SELECTION", "select a node before editing");
      }
      session.project = applyEdit(session.project, session.selectedPath, property, value);
      await runtime.loadProject(session.project);
      await runtime.seek(session.frame);
      return editableValues(session.project, session.selectedPath);
    },
    async seek(frame) {
      session.frame = Math.max(0, Math.trunc(frame) || 0);
      return runtime.seek(session.frame);
    },
  };
  return session;
}
