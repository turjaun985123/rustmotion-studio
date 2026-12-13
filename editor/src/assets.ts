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

// ---------------------------------------------------------------------------
// Wave 18: assets, DCC interchange & pipeline (pure logic).
//
// Everything below is deterministic and side-effect free: the
// import wizard stages a plan, the bridge/Tauri side executes
// it. Support levels are honest scope, not aspirations:
// "full" = round-trips through the engine, "subset" = a named
// subset imports (see note), "typed-unsupported" = recognised
// and refused with a typed reason instead of a silent failure.
// ---------------------------------------------------------------------------

export type AssetFormatKind =
  | "model"
  | "scene"
  | "image"
  | "audio"
  | "font"
  | "video"
  | "archive"
  | "unknown";

export type FormatSupport =
  | "full"
  | "subset"
  | "typed-unsupported"
  | "unknown";

export interface FormatDetection {
  /** Canonical format id, e.g. "glb", "jpeg", "lottie". */
  format: string;
  kind: AssetFormatKind;
  supported: FormatSupport;
  note: string;
  via: "extension" | "magic" | "extension+magic" | "none";
  /** True when the file signature disagrees with the extension. */
  mismatch: boolean;
}

interface CatalogEntry {
  format: string;
  kind: AssetFormatKind;
  supported: FormatSupport;
  note: string;
}

const FORMAT_CATALOG: Record<string, CatalogEntry> = {
  glb: { format: "glb", kind: "model", supported: "full", note: "glTF binary: mesh, PBR material, skin, morph targets (animated), cameras, KHR_lights_punctual." },
  gltf: { format: "gltf", kind: "model", supported: "full", note: "glTF JSON + sidecars: mesh, PBR material, skin, morph targets (animated), cameras, KHR_lights_punctual." },
  obj: { format: "obj", kind: "model", supported: "subset", note: "OBJ subset: static mesh + MTL material/texture. No skin, morph, camera or animation." },
  mtl: { format: "mtl", kind: "model", supported: "subset", note: "OBJ material library sidecar; import alongside its .obj." },
  usd: { format: "usd", kind: "scene", supported: "subset", note: "USD subset: mesh, material, transform and time-sampled animation. No UsdSkel skinning." },
  usda: { format: "usda", kind: "scene", supported: "subset", note: "USD ASCII subset: mesh, material, transform and time-sampled animation. No UsdSkel skinning." },
  usdc: { format: "usd", kind: "scene", supported: "subset", note: "USD crate subset: mesh, material, transform and time-sampled animation. No UsdSkel skinning." },
  usdz: { format: "usdz", kind: "scene", supported: "subset", note: "USDZ package subset: USD scene + bundled textures, same limits as USD." },
  fbx: { format: "fbx", kind: "model", supported: "typed-unsupported", note: "FBX is recognised but not imported; convert to glTF/GLB in your DCC first." },
  abc: { format: "alembic", kind: "scene", supported: "typed-unsupported", note: "Alembic mesh cache is recognised but not imported; bake to glTF morph/animation first." },
  stl: { format: "stl", kind: "model", supported: "subset", note: "STL subset: triangle mesh only, no material, UVs or animation." },
  ply: { format: "ply", kind: "model", supported: "subset", note: "PLY subset: mesh + vertex colours, no skin or animation." },
  svg: { format: "svg", kind: "image", supported: "subset", note: "SVG subset: paths/shapes and fills become vector layers; filters and scripts are dropped." },
  lottie: { format: "lottie", kind: "image", supported: "subset", note: "Lottie subset: shape/image layers and keyframes; expressions are dropped." },
  json: { format: "lottie", kind: "image", supported: "subset", note: "JSON assumed to be Lottie; validated on import (needs v/fr/layers keys)." },
  png: { format: "png", kind: "image", supported: "full", note: "PNG texture/layer image, alpha preserved." },
  jpg: { format: "jpeg", kind: "image", supported: "full", note: "JPEG texture/layer image." },
  jpeg: { format: "jpeg", kind: "image", supported: "full", note: "JPEG texture/layer image." },
  webp: { format: "webp", kind: "image", supported: "full", note: "WebP texture/layer image, alpha preserved." },
  gif: { format: "gif", kind: "image", supported: "subset", note: "GIF subset: first frame (or frame sequence) as image; no timing guarantees." },
  bmp: { format: "bmp", kind: "image", supported: "full", note: "BMP texture/layer image." },
  ktx2: { format: "ktx2", kind: "image", supported: "subset", note: "KTX2 GPU texture subset: Basis payload transcoded for the target GPU." },
  wav: { format: "wav", kind: "audio", supported: "full", note: "WAV audio clip." },
  mp3: { format: "mp3", kind: "audio", supported: "full", note: "MP3 audio clip." },
  ogg: { format: "ogg", kind: "audio", supported: "full", note: "Ogg Vorbis audio clip." },
  flac: { format: "flac", kind: "audio", supported: "full", note: "FLAC audio clip." },
  m4a: { format: "m4a", kind: "audio", supported: "subset", note: "M4A/AAC subset: decoded to PCM on import." },
  ttf: { format: "ttf", kind: "font", supported: "full", note: "TrueType font for subtitles/text layers." },
  otf: { format: "otf", kind: "font", supported: "full", note: "OpenType font for subtitles/text layers." },
  woff: { format: "woff", kind: "font", supported: "subset", note: "WOFF subset: decompressed to TTF/OTF on import." },
  woff2: { format: "woff2", kind: "font", supported: "subset", note: "WOFF2 subset: decompressed to TTF/OTF on import." },
  mp4: { format: "mp4", kind: "video", supported: "subset", note: "MP4 subset: proxy/poster frames for reference; not a render input." },
  mov: { format: "mov", kind: "video", supported: "subset", note: "MOV subset: proxy/poster frames for reference; not a render input." },
  tar: { format: "tar", kind: "archive", supported: "subset", note: "Tar package: entries are staged individually through the import plan." },
  zip: { format: "zip", kind: "archive", supported: "subset", note: "Zip package: entries are staged individually through the import plan." },
};

const CATALOG_BY_FORMAT: Record<string, CatalogEntry> = {};
for (const entry of Object.values(FORMAT_CATALOG)) {
  if (!CATALOG_BY_FORMAT[entry.format]) CATALOG_BY_FORMAT[entry.format] = entry;
}

function extensionOf(name: string): string {
  const base = baseName(name);
  const dot = base.lastIndexOf(".");
  return dot > 0 ? base.slice(dot + 1).toLowerCase() : "";
}

function bytesStartWith(
  bytes: Uint8Array,
  signature: readonly number[],
  offset = 0,
): boolean {
  if (bytes.length < offset + signature.length) return false;
  return signature.every((b, i) => bytes[offset + i] === b);
}

function asciiAt(bytes: Uint8Array, offset: number, length: number): string {
  let out = "";
  for (let i = offset; i < Math.min(bytes.length, offset + length); i += 1) {
    out += String.fromCharCode(bytes[i]);
  }
  return out;
}

function headText(bytes: Uint8Array, length = 1024): string {
  return asciiAt(bytes, 0, length);
}

/** Format id from magic bytes / content sniffing, or null. */
function formatFromMagic(bytes: Uint8Array): string | null {
  if (bytes.length === 0) return null;
  if (asciiAt(bytes, 0, 4) === "glTF") return "glb";
  if (bytesStartWith(bytes, [0x89, 0x50, 0x4e, 0x47])) return "png";
  if (bytesStartWith(bytes, [0xff, 0xd8, 0xff])) return "jpeg";
  if (asciiAt(bytes, 0, 4) === "GIF8") return "gif";
  if (asciiAt(bytes, 0, 2) === "BM") return "bmp";
  if (asciiAt(bytes, 0, 4) === "RIFF" && asciiAt(bytes, 8, 4) === "WEBP") return "webp";
  if (asciiAt(bytes, 0, 4) === "RIFF" && asciiAt(bytes, 8, 4) === "WAVE") return "wav";
  if (asciiAt(bytes, 0, 4) === "OggS") return "ogg";
  if (asciiAt(bytes, 0, 4) === "fLaC") return "flac";
  if (
    asciiAt(bytes, 0, 3) === "ID3" ||
    (bytes[0] === 0xff && (bytes[1] === 0xfb || bytes[1] === 0xf3 || bytes[1] === 0xf2))
  ) return "mp3";
  if (bytesStartWith(bytes, [0xab, 0x4b, 0x54, 0x58, 0x20, 0x32, 0x30, 0xbb])) return "ktx2";
  if (asciiAt(bytes, 0, 18) === "Kaydara FBX Binary") return "fbx";
  if (asciiAt(bytes, 0, 8) === "PXR-USDC") return "usd";
  if (bytesStartWith(bytes, [0x50, 0x4b, 0x03, 0x04])) return "zip";
  if (asciiAt(bytes, 257, 5) === "ustar") return "tar";
  if (asciiAt(bytes, 0, 4) === "OTTO") return "otf";
  if (asciiAt(bytes, 0, 4) === "wOF2") return "woff2";
  if (asciiAt(bytes, 0, 4) === "wOFF") return "woff";
  if (bytesStartWith(bytes, [0x00, 0x01, 0x00, 0x00]) || asciiAt(bytes, 0, 4) === "true") return "ttf";
  if (asciiAt(bytes, 4, 4) === "ftyp") {
    return asciiAt(bytes, 8, 4).startsWith("qt") ? "mov" : "mp4";
  }
  const text = headText(bytes);
  const trimmed = text.trimStart();
  if (trimmed.startsWith("#usda")) return "usda";
  if (trimmed.startsWith("ply\n") || trimmed.startsWith("ply\r")) return "ply";
  if (text.includes("<svg")) return "svg";
  if (text.includes("FBXHeaderExtension")) return "fbx";
  if (trimmed.startsWith("{")) {
    if (/"layers"\s*:/.test(text) && /"fr"\s*:/.test(text)) return "lottie";
    if (/"asset"\s*:/.test(text) && /"version"\s*:/.test(text)) return "gltf";
    return null;
  }
  if (/^newmtl\s/m.test(text)) return "mtl";
  if (/^solid\s/.test(trimmed) && text.includes("facet")) return "stl";
  const objSignals = [/^v\s/m, /^vn\s/m, /^vt\s/m, /^f\s/m, /^mtllib\s/m]
    .filter((re) => re.test(text)).length;
  if (objSignals >= 2) return "obj";
  return null;
}

/**
 * Detect an asset format from filename/extension plus optional
 * magic bytes. When both are present and disagree the signature
 * wins and `mismatch` is set (containers excepted: a .usdz is a
 * zip, a .json may be Lottie or glTF).
 */
export function detectFormat(
  name: string,
  bytes?: Uint8Array | readonly number[],
): FormatDetection {
  const lower = name.toLowerCase();
  if (lower.endsWith(".tar.gz") || lower.endsWith(".tgz")) {
    return {
      format: "tar.gz", kind: "archive", supported: "subset",
      note: "Gzipped tar package: entries are staged individually through the import plan.",
      via: "extension", mismatch: false,
    };
  }
  const ext = extensionOf(name);
  const byExt = FORMAT_CATALOG[ext];
  const magic = bytes ? formatFromMagic(Uint8Array.from(bytes)) : null;
  const byMagic = magic ? CATALOG_BY_FORMAT[magic] : undefined;

  if (byMagic && byExt) {
    if (byMagic.format === byExt.format) {
      return { ...byExt, via: "extension+magic", mismatch: false };
    }
    if (ext === "usdz" && magic === "zip") {
      return { ...byExt, via: "extension+magic", mismatch: false };
    }
    if (ext === "json") {
      // Content resolves the ambiguous .json extension.
      return { ...byMagic, via: "magic", mismatch: false };
    }
    return {
      ...byMagic,
      note: `${byMagic.note} Extension .${ext} disagrees with the file signature; signature wins.`,
      via: "magic",
      mismatch: true,
    };
  }
  if (byMagic) return { ...byMagic, via: "magic", mismatch: false };
  if (byExt) return { ...byExt, via: "extension", mismatch: false };
  return {
    format: ext || "unknown",
    kind: "unknown",
    supported: "unknown",
    note: ext
      ? `Unrecognised extension .${ext}; not imported.`
      : "No extension and no recognisable signature; not imported.",
    via: "none",
    mismatch: false,
  };
}

// --- Interchange fidelity matrix -------------------------------------------

export type Fidelity = "full" | "subset" | "none";
export type InterchangeFeature =
  | "mesh" | "material" | "texture" | "camera"
  | "light" | "skin" | "morph" | "animation";

export const INTERCHANGE_FEATURES: readonly InterchangeFeature[] = [
  "mesh", "material", "texture", "camera", "light", "skin", "morph", "animation",
];

export interface InterchangeRow {
  format: string;
  label: string;
  supported: FormatSupport;
  features: Record<InterchangeFeature, Fidelity>;
  note: string;
}

function row(
  format: string,
  label: string,
  supported: FormatSupport,
  features: Partial<Record<InterchangeFeature, Fidelity>>,
  note: string,
): InterchangeRow {
  const full: Record<InterchangeFeature, Fidelity> = {
    mesh: "none", material: "none", texture: "none", camera: "none",
    light: "none", skin: "none", morph: "none", animation: "none",
  };
  return { format, label, supported, features: { ...full, ...features }, note };
}

/** Honest per-format fidelity; mirrors detectFormat support levels. */
export const INTERCHANGE_MATRIX: readonly InterchangeRow[] = [
  row("glb", "glTF / GLB", "full",
    { mesh: "full", material: "full", texture: "full", camera: "full", light: "subset", skin: "full", morph: "full", animation: "full" },
    "Reference interchange format. Lights via KHR_lights_punctual (subset); morph targets animate."),
  row("obj", "OBJ + MTL", "subset",
    { mesh: "full", material: "subset", texture: "subset" },
    "Static mesh and basic material only; no skin, morph, camera or animation."),
  row("usda", "USD / USDA / USDZ", "subset",
    { mesh: "full", material: "subset", texture: "subset", camera: "subset", light: "subset", animation: "subset" },
    "Mesh, material, transform and time-sampled animation; no UsdSkel skinning or blend shapes."),
  row("stl", "STL", "subset",
    { mesh: "full" },
    "Triangle soup only: no material, UVs, hierarchy or animation."),
  row("ply", "PLY", "subset",
    { mesh: "full", material: "subset" },
    "Mesh plus vertex colours; no skin or animation."),
  row("svg", "SVG", "subset",
    { mesh: "subset", material: "subset", animation: "subset" },
    "Paths/shapes and fills become vector layers; filters, scripts dropped."),
  row("lottie", "Lottie JSON", "subset",
    { mesh: "subset", material: "subset", texture: "subset", morph: "subset", animation: "subset" },
    "Shape/image layers and keyframes; expressions dropped."),
  row("fbx", "FBX", "typed-unsupported",
    {},
    "Recognised and refused with a typed error; convert to glTF/GLB in the DCC."),
  row("alembic", "Alembic (.abc)", "typed-unsupported",
    {},
    "Mesh cache recognised and refused; bake to glTF morph/animation first."),
];

export function interchangeRow(format: string): InterchangeRow | null {
  const id = format.toLowerCase();
  if (id === "gltf") return INTERCHANGE_MATRIX[0];
  if (id === "usd" || id === "usdc" || id === "usdz") {
    return INTERCHANGE_MATRIX.find((r) => r.format === "usda") ?? null;
  }
  if (id === "abc") return INTERCHANGE_MATRIX.find((r) => r.format === "alembic") ?? null;
  return INTERCHANGE_MATRIX.find((r) => r.format === id) ?? null;
}

export function fidelitySummary(r: InterchangeRow): Record<Fidelity, number> {
  const counts: Record<Fidelity, number> = { full: 0, subset: 0, none: 0 };
  for (const feature of INTERCHANGE_FEATURES) counts[r.features[feature]] += 1;
  return counts;
}

// --- Import plan ------------------------------------------------------------

export interface ImportCandidate {
  name: string;
  size: number;
  sha256?: string | null;
  bytes?: Uint8Array;
}

export interface InventoryEntry {
  path: string;
  sha256?: string | null;
  kind?: string;
}

export type ImportAction =
  | "import" | "dedupe" | "conflict" | "quarantine" | "unsupported";

export interface ImportPlanEntry {
  name: string;
  size: number;
  sha256: string | null;
  format: string;
  kind: AssetFormatKind;
  supported: FormatSupport;
  action: ImportAction;
  /** Destination under assets/ (proposed rename on conflict), or null. */
  destination: string | null;
  /** Existing path this candidate duplicates, when action is dedupe. */
  dedupeOf: string | null;
  warnings: string[];
}

export interface ImportPlan {
  entries: ImportPlanEntry[];
  counts: Record<ImportAction, number>;
  totalBytes: number;
  /** Bytes that would actually be copied (action === "import"). */
  importBytes: number;
}

export const OVERSIZE_BYTES = 64 * 1024 * 1024;

function cmpStr(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

function normalizePath(path: string): string {
  return path.replace(/\\/g, "/").replace(/^\.\//, "");
}

function hasTraversal(name: string): boolean {
  const normalized = name.replace(/\\/g, "/");
  return (
    normalized.startsWith("/") ||
    /^[a-zA-Z]:\//.test(normalized) ||
    normalized.split("/").includes("..") ||
    normalized.includes("\0")
  );
}

function stemOf(name: string): string {
  return baseName(name).replace(/\.[^.]+$/, "");
}

function renamedDestination(destRoot: string, base: string, taken: Set<string>): string {
  const dot = base.lastIndexOf(".");
  const stem = dot > 0 ? base.slice(0, dot) : base;
  const ext = dot > 0 ? base.slice(dot) : "";
  for (let n = 2; ; n += 1) {
    const candidate = `${destRoot}/${stem}-${n}${ext}`;
    if (!taken.has(candidate.toLowerCase())) return candidate;
  }
}

/**
 * Stage an import plan for candidate files against the existing
 * inventory. Deterministic: candidates are processed in name
 * order, so the same inputs always produce the same plan.
 * Nothing is copied here; the caller executes "import" entries.
 */
export function buildImportPlan(
  candidates: readonly ImportCandidate[],
  inventory: readonly InventoryEntry[],
  options?: { destRoot?: string; oversizeBytes?: number },
): ImportPlan {
  const destRoot = (options?.destRoot ?? "assets").replace(/\/+$/, "");
  const oversize = options?.oversizeBytes ?? OVERSIZE_BYTES;

  const inventoryByHash = new Map<string, InventoryEntry>();
  const inventoryByBase = new Map<string, InventoryEntry>();
  const takenDestinations = new Set<string>();
  for (const entry of inventory) {
    const path = normalizePath(entry.path);
    takenDestinations.add(path.toLowerCase());
    if (entry.sha256 && !inventoryByHash.has(entry.sha256)) {
      inventoryByHash.set(entry.sha256, entry);
    }
    const base = baseName(path).toLowerCase();
    if (!inventoryByBase.has(base)) inventoryByBase.set(base, entry);
  }

  const sorted = [...candidates].sort(
    (a, b) => cmpStr(a.name.toLowerCase(), b.name.toLowerCase()) || cmpStr(a.name, b.name),
  );
  const plannedByHash = new Map<string, string>();
  const entries: ImportPlanEntry[] = [];

  for (const candidate of sorted) {
    const detection = detectFormat(candidate.name, candidate.bytes);
    const sha = candidate.sha256 ?? null;
    const base = baseName(candidate.name.replace(/\\/g, "/"));
    const warnings: string[] = [];
    let action: ImportAction = "import";
    let destination: string | null = `${destRoot}/${base}`;
    let dedupeOf: string | null = null;

    if (candidate.size > oversize) {
      warnings.push(
        `oversize: ${formatBytes(candidate.size)} exceeds the ${formatBytes(oversize)} soft limit`,
      );
    }
    if (detection.mismatch) {
      warnings.push(`extension/signature mismatch: content is ${detection.format}`);
    }

    if (hasTraversal(candidate.name) || !base || base === "." || base === "..") {
      action = "quarantine";
      destination = null;
      warnings.push("path traversal or empty name; quarantined, never written");
    } else if (candidate.size <= 0) {
      action = "quarantine";
      destination = null;
      warnings.push("empty file; quarantined");
    } else if (
      detection.supported === "typed-unsupported" ||
      detection.supported === "unknown"
    ) {
      action = "unsupported";
      destination = null;
      warnings.push(detection.note);
    } else if (sha && inventoryByHash.has(sha)) {
      action = "dedupe";
      dedupeOf = normalizePath(inventoryByHash.get(sha)?.path ?? "");
      destination = dedupeOf;
      warnings.push(`duplicate hash of ${dedupeOf}; not copied again`);
    } else if (sha && plannedByHash.has(sha)) {
      action = "dedupe";
      dedupeOf = plannedByHash.get(sha) ?? null;
      destination = dedupeOf;
      warnings.push(`duplicate hash of planned import ${dedupeOf}; not copied again`);
    } else {
      const clash = inventoryByBase.get(base.toLowerCase());
      const destinationTaken =
        destination !== null && takenDestinations.has(destination.toLowerCase());
      if (clash || destinationTaken) {
        action = "conflict";
        warnings.push(
          clash && sha && clash.sha256 && clash.sha256 !== sha
            ? `name collision with ${normalizePath(clash.path)} but different hash`
            : `name collision with existing ${clash ? normalizePath(clash.path) : destination}; hash unverified`,
        );
        destination = renamedDestination(destRoot, base, takenDestinations);
        warnings.push(`proposed destination ${destination}; needs a decision`);
      } else if (detection.kind === "archive") {
        warnings.push("archive: entries will be staged individually on import");
      }
    }

    if (action === "conflict" && destination) {
      // Reserve the proposed rename so a second conflict with the
      // same basename proposes a different destination.
      takenDestinations.add(destination.toLowerCase());
    }
    if (action === "import" && destination) {
      takenDestinations.add(destination.toLowerCase());
      if (sha) plannedByHash.set(sha, destination);
    }
    entries.push({
      name: candidate.name,
      size: candidate.size,
      sha256: sha,
      format: detection.format,
      kind: detection.kind,
      supported: detection.supported,
      action,
      destination,
      dedupeOf,
      warnings,
    });
  }

  const counts: Record<ImportAction, number> = {
    import: 0, dedupe: 0, conflict: 0, quarantine: 0, unsupported: 0,
  };
  let totalBytes = 0;
  let importBytes = 0;
  for (const entry of entries) {
    counts[entry.action] += 1;
    totalBytes += Math.max(0, entry.size);
    if (entry.action === "import") importBytes += Math.max(0, entry.size);
  }
  return { entries, counts, totalBytes, importBytes };
}

// --- Relink candidate ranking ----------------------------------------------

export interface MissingAsset {
  path: string;
  sha256?: string | null;
}

export interface RelinkCandidate {
  path: string;
  sha256?: string | null;
  size?: number;
}

export interface RelinkMatch {
  path: string;
  /** 0..100; hash match is 100. */
  score: number;
  reasons: string[];
}

function levenshtein(a: string, b: string): number {
  const rows = a.length + 1;
  const cols = b.length + 1;
  const dist: number[][] = Array.from({ length: rows }, (_, i) =>
    Array.from({ length: cols }, (_, j) => (i === 0 ? j : j === 0 ? i : 0)),
  );
  for (let i = 1; i < rows; i += 1) {
    for (let j = 1; j < cols; j += 1) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1;
      dist[i][j] = Math.min(dist[i - 1][j] + 1, dist[i][j - 1] + 1, dist[i - 1][j - 1] + cost);
    }
  }
  return dist[a.length][b.length];
}

/** Stem similarity 0..1 (edit ratio blended with token overlap). */
export function stemSimilarity(a: string, b: string): number {
  const sa = a.toLowerCase();
  const sb = b.toLowerCase();
  if (!sa || !sb) return 0;
  if (sa === sb) return 1;
  const editRatio = 1 - levenshtein(sa, sb) / Math.max(sa.length, sb.length);
  const tokens = (s: string) => new Set(s.split(/[^a-z0-9]+/).filter(Boolean));
  const ta = tokens(sa);
  const tb = tokens(sb);
  const shared = [...ta].filter((t) => tb.has(t)).length;
  const jaccard = ta.size + tb.size - shared === 0
    ? 0
    : shared / (ta.size + tb.size - shared);
  return Math.max(0, Math.min(1, Math.max(editRatio, jaccard)));
}

/**
 * Rank relink candidates for a missing asset:
 * exact hash > exact basename > exact stem > similar stem >
 * same extension. Ties break by path for determinism.
 */
export function rankRelinkCandidates(
  missing: MissingAsset,
  candidates: readonly RelinkCandidate[],
  limit = 5,
): RelinkMatch[] {
  const missingBase = baseName(normalizePath(missing.path)).toLowerCase();
  const missingStem = stemOf(missing.path).toLowerCase();
  const missingExt = extensionOf(missing.path);
  const missingDir = normalizePath(missing.path).split("/").slice(0, -1).join("/");

  const matches: RelinkMatch[] = [];
  for (const candidate of candidates) {
    const path = normalizePath(candidate.path);
    const reasons: string[] = [];
    let score = 0;
    if (missing.sha256 && candidate.sha256 && missing.sha256 === candidate.sha256) {
      score = 100;
      reasons.push("exact sha256 match");
    } else if (baseName(path).toLowerCase() === missingBase) {
      score = 80;
      reasons.push("same basename");
    } else if (stemOf(path).toLowerCase() === missingStem) {
      score = 60;
      reasons.push("same stem, different extension");
    } else {
      const similarity = stemSimilarity(missingStem, stemOf(path));
      if (similarity >= 0.4) {
        score = Math.round(similarity * 40);
        reasons.push(`similar stem (${Math.round(similarity * 100)}%)`);
      }
    }
    if (score < 100 && missingExt && extensionOf(path) === missingExt) {
      score += 10;
      reasons.push(`same extension .${missingExt}`);
    }
    const dir = path.split("/").slice(0, -1).join("/");
    if (score > 0 && score < 100 && missingDir && dir === missingDir) {
      score += 5;
      reasons.push("same folder");
    }
    if (score > 0) matches.push({ path, score: Math.min(100, score), reasons });
  }
  matches.sort((a, b) => b.score - a.score || cmpStr(a.path, b.path));
  return matches.slice(0, Math.max(0, limit));
}

// --- License / credits aggregation ------------------------------------------

export interface LicensedAsset {
  path: string;
  license?: string | null;
  author?: string | null;
  attribution?: string | null;
  source?: string | null;
}

export interface CreditsEntry {
  path: string;
  author: string | null;
  attribution: string;
  license: string;
  source: string | null;
}

export interface CreditsGroup {
  license: string;
  entries: CreditsEntry[];
}

export interface CreditsManifest {
  groups: CreditsGroup[];
  total: number;
  missingLicense: string[];
  warnings: string[];
}

const ATTRIBUTION_LICENSE = /cc[-\s]?by|mit|apache|bsd|mpl/i;

/**
 * Aggregate per-asset license/author/attribution into a credits
 * manifest grouped by license (Unknown last). Assets without a
 * license, and attribution-requiring licenses without an author
 * or attribution line, produce warnings — never silent drops.
 */
export function buildCreditsManifest(
  assets: readonly LicensedAsset[],
): CreditsManifest {
  const sorted = [...assets].sort((a, b) => cmpStr(normalizePath(a.path), normalizePath(b.path)));
  const byLicense = new Map<string, CreditsGroup>();
  const missingLicense: string[] = [];
  const warnings: string[] = [];

  for (const asset of sorted) {
    const path = normalizePath(asset.path);
    const license = asset.license?.trim() || "Unknown";
    const author = asset.author?.trim() || null;
    const attribution = asset.attribution?.trim() || author || baseName(path);
    if (license === "Unknown") {
      missingLicense.push(path);
      warnings.push(`${path}: no license recorded`);
    } else if (ATTRIBUTION_LICENSE.test(license) && !asset.attribution?.trim() && !author) {
      warnings.push(`${path}: license ${license} requires attribution but none recorded`);
    }
    const key = license.toLowerCase();
    let group = byLicense.get(key);
    if (!group) {
      group = { license, entries: [] };
      byLicense.set(key, group);
    }
    group.entries.push({
      path,
      author,
      attribution,
      license: group.license,
      source: asset.source?.trim() || null,
    });
  }

  const groups = [...byLicense.values()].sort((a, b) => {
    if (a.license === "Unknown") return 1;
    if (b.license === "Unknown") return -1;
    return cmpStr(a.license.toLowerCase(), b.license.toLowerCase());
  });
  return { groups, total: sorted.length, missingLicense, warnings };
}

export function creditsMarkdown(manifest: CreditsManifest): string {
  const lines = ["# Credits", ""];
  for (const group of manifest.groups) {
    lines.push(`## ${group.license}`, "");
    for (const entry of group.entries) {
      const source = entry.source ? ` (${entry.source})` : "";
      lines.push(`- ${entry.attribution} — ${entry.path}${source}`);
    }
    lines.push("");
  }
  if (manifest.warnings.length > 0) {
    lines.push("## Warnings", "");
    for (const warning of manifest.warnings) lines.push(`- ${warning}`);
    lines.push("");
  }
  return lines.join("\n");
}

// --- Dependency / usage report ----------------------------------------------

export interface AssetReference {
  assetPath: string;
  usedBy: readonly string[];
}

export interface UsageEntry {
  path: string;
  usedBy: string[];
}

export interface UsageReport {
  used: UsageEntry[];
  unreferenced: string[];
  missing: UsageEntry[];
  counts: { used: number; unreferenced: number; missing: number };
}

/**
 * Cross-reference the asset inventory against project references:
 * used assets, unreferenced inventory (safe-delete candidates),
 * and referenced-but-missing assets (relink candidates).
 */
export function buildUsageReport(
  assets: readonly (string | { path: string })[],
  references: readonly AssetReference[],
): UsageReport {
  const inventory = new Set(
    assets.map((a) => normalizePath(typeof a === "string" ? a : a.path)),
  );
  const refsByPath = new Map<string, Set<string>>();
  for (const ref of references) {
    const path = normalizePath(ref.assetPath);
    let usedBy = refsByPath.get(path);
    if (!usedBy) {
      usedBy = new Set();
      refsByPath.set(path, usedBy);
    }
    for (const user of ref.usedBy) usedBy.add(user);
  }

  const used: UsageEntry[] = [];
  const missing: UsageEntry[] = [];
  for (const [path, usedBy] of refsByPath) {
    const entry = { path, usedBy: [...usedBy].sort(cmpStr) };
    if (inventory.has(path)) used.push(entry);
    else missing.push(entry);
  }
  const unreferenced = [...inventory]
    .filter((path) => !refsByPath.has(path))
    .sort(cmpStr);
  used.sort((a, b) => cmpStr(a.path, b.path));
  missing.sort((a, b) => cmpStr(a.path, b.path));
  return {
    used,
    unreferenced,
    missing,
    counts: { used: used.length, unreferenced: unreferenced.length, missing: missing.length },
  };
}

// --- Image derivative policy -------------------------------------------------

export type DerivativeTarget = "native" | "web" | "low-resource";

export interface DerivativePlan {
  target: DerivativeTarget;
  sourceWidth: number;
  sourceHeight: number;
  maxDimension: number;
  width: number;
  height: number;
  mipLevels: number;
  generateMips: boolean;
  format: "ktx2" | "webp" | "png";
  notes: string[];
}

const DERIVATIVE_POLICY: Record<
  DerivativeTarget,
  { maxDimension: number; format: DerivativePlan["format"]; mips: boolean }
> = {
  native: { maxDimension: Number.POSITIVE_INFINITY, format: "ktx2", mips: true },
  web: { maxDimension: 2048, format: "webp", mips: false },
  "low-resource": { maxDimension: 512, format: "ktx2", mips: true },
};

/**
 * Deterministic derivative plan for an image: never upscales,
 * preserves aspect, mip chain is the full power-of-two ladder
 * when the target generates mips (native / low-resource GPU).
 */
export function planImageDerivative(
  image: { width: number; height: number; hasAlpha?: boolean },
  target: DerivativeTarget,
): DerivativePlan {
  const { width: sourceWidth, height: sourceHeight } = image;
  if (
    !Number.isFinite(sourceWidth) || !Number.isFinite(sourceHeight) ||
    sourceWidth <= 0 || sourceHeight <= 0
  ) {
    throw new RangeError(`invalid image size ${sourceWidth}x${sourceHeight}`);
  }
  const policy = DERIVATIVE_POLICY[target];
  const longest = Math.max(sourceWidth, sourceHeight);
  const maxDimension = Math.min(policy.maxDimension, longest);
  const scale = Math.min(1, maxDimension / longest);
  const width = Math.max(1, Math.round(sourceWidth * scale));
  const height = Math.max(1, Math.round(sourceHeight * scale));
  const mipLevels = policy.mips
    ? Math.floor(Math.log2(Math.max(width, height))) + 1
    : 1;
  const notes: string[] = [];
  if (scale < 1) notes.push(`downscaled ${sourceWidth}x${sourceHeight} -> ${width}x${height}`);
  else notes.push("source kept at native resolution (never upscaled)");
  if (policy.mips) notes.push(`${mipLevels} mip levels for GPU sampling`);
  else notes.push("no mip chain; browser scales the single level");
  if (image.hasAlpha && policy.format === "webp") notes.push("alpha preserved in WebP");
  return {
    target,
    sourceWidth,
    sourceHeight,
    maxDimension,
    width,
    height,
    mipLevels,
    generateMips: policy.mips,
    format: policy.format,
    notes,
  };
}
