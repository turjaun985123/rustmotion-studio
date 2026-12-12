import { hasScenes } from "./scenes";
import type { Edit, Project } from "./types";

// Asset browser model. In Tauri mode the list comes from the
// bridge (list_assets: existence + sha256 status checked on
// disk). In demo mode it is derived from the project's asset
// references and honestly labelled unchecked ("unhashed").

export type AssetStatus = "ok" | "missing" | "modified" | "unhashed";

export interface AssetInfo {
  uid: string;
  id: string;
  path: string;
  /** Free-form kind tag: "model", "audio", "image", "font", ... */
  kind: string;
  exists: boolean;
  size_bytes: number;
  sha256: string | null;
  expected_sha256: string | null;
  status: AssetStatus;
}

const KIND_BY_EXT: Record<string, string> = {
  glb: "model",
  gltf: "model",
  fbx: "model",
  obj: "model",
  wav: "audio",
  mp3: "audio",
  ogg: "audio",
  flac: "audio",
  m4a: "audio",
  png: "image",
  jpg: "image",
  jpeg: "image",
  webp: "image",
  gif: "image",
  svg: "image",
  ttf: "font",
  otf: "font",
};

export function assetKindFromPath(path: string): string {
  const ext = path.split(".").pop()?.toLowerCase() ?? "";
  return KIND_BY_EXT[ext] ?? "other";
}

export function assetKind(asset: Pick<AssetInfo, "kind" | "path">): string {
  return asset.kind && asset.kind !== "other"
    ? asset.kind
    : assetKindFromPath(asset.path);
}

function baseName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

function idFromPath(path: string): string {
  return baseName(path)
    .replace(/\.[^.]+$/, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "") || "asset";
}

/** Demo-mode asset list derived from project references. */
export function deriveDemoAssets(project: Project): AssetInfo[] {
  const byPath = new Map<string, AssetInfo>();
  const add = (path: string, id?: string, uid?: string, kind?: string) => {
    if (!path || byPath.has(path)) return;
    byPath.set(path, {
      uid: uid ?? `demo-${path}`,
      id: id ?? idFromPath(path),
      path,
      kind: kind ?? assetKindFromPath(path),
      exists: false,
      size_bytes: 0,
      sha256: null,
      expected_sha256: null,
      status: "unhashed",
    });
  };
  for (const asset of project.assets ?? []) {
    add(asset.path, asset.id, asset.uid, asset.kind);
  }
  const scenes = hasScenes(project) ? (project.scenes ?? []) : [null];
  for (const scene of scenes) {
    const view = scene ?? project;
    for (const c of view.characters) add(c.asset);
    for (const c of view.audio_clips) add(c.file);
    for (const d of view.dialogue) if (d.audio) add(d.audio);
    for (const l of view.layers) {
      if ("Image" in l.kind) add(l.kind.Image.asset);
    }
  }
  return [...byPath.values()];
}

export function formatBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return "—";
  const units = ["B", "KB", "MB", "GB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value >= 100 ? Math.round(value) : value.toFixed(1)} ${units[unit]}`;
}

export function shortSha(sha: string | null | undefined): string {
  return sha ? sha.slice(0, 8) : "—";
}

/**
 * Map an asset dropped on the timeline to the edit that places
 * it: model -> character, audio -> audio clip, image -> image
 * layer. Returns null for kinds with no timeline placement.
 * `frame` is scene-local; the caller wraps in inScene when the
 * project is multi-scene.
 */
export function dropEditForAsset(
  asset: Pick<AssetInfo, "id" | "path" | "kind">,
  frame: number,
  options?: { id?: string; durationFrames?: number },
): Edit | null {
  const kind = assetKind(asset);
  const id = options?.id ?? asset.id ?? idFromPath(asset.path);
  const start = Math.max(0, Math.round(frame));
  if (kind === "model") return { type: "addCharacter", id, asset: asset.path };
  if (kind === "audio")
    return { type: "addAudio", id, file: asset.path, start_frame: start };
  if (kind === "image") {
    return {
      type: "addImageLayer",
      id,
      asset: asset.path,
      start_frame: start,
      duration_frames: Math.max(1, options?.durationFrames ?? 90),
    };
  }
  return null;
}

/** Unique entity id based on `base`, avoiding `taken`. */
export function uniqueEntityId(base: string, taken: Iterable<string>): string {
  const set = new Set(taken);
  const clean = idFromPath(base) || "item";
  if (!set.has(clean)) return clean;
  for (let n = 2; ; n += 1) {
    const candidate = `${clean}-${n}`;
    if (!set.has(candidate)) return candidate;
  }
}
