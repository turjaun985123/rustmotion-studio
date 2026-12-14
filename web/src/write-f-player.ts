// Write-all domain F (F05-F08): TypeScript mirror of
// crates/rm-web/src/write_f_player.rs pure logic. Erasable
// type syntax only. Code-exists, unverified (write-only).

export type HandshakeState =
  | { kind: "awaitingReady" }
  | { kind: "awaitingEcho"; nonce: string }
  | { kind: "established"; origin: string }
  | { kind: "rejected"; code: string };

export interface EmbedHandshake {
  state: HandshakeState;
  allowedOrigins: string[];
}

export function newHandshake(allowedOrigins: string[]): EmbedHandshake {
  return { state: { kind: "awaitingReady" }, allowedOrigins };
}

export function handshakeReady(hs: EmbedHandshake, nonce: string): string | null {
  if (nonce.length < 16) {
    hs.state = { kind: "rejected", code: "wf_embed_nonce_short" };
    return "wf_embed_nonce_short";
  }
  hs.state = { kind: "awaitingEcho", nonce };
  return null;
}

export function handshakeEcho(hs: EmbedHandshake, origin: string, nonce: string): string | null {
  if (hs.state.kind !== "awaitingEcho") return "wf_embed_echo_out_of_order";
  if (!hs.allowedOrigins.includes(origin)) {
    hs.state = { kind: "rejected", code: "wf_embed_origin_denied" };
    return "wf_embed_origin_denied";
  }
  if (nonce !== hs.state.nonce) {
    hs.state = { kind: "rejected", code: "wf_embed_nonce_mismatch" };
    return "wf_embed_nonce_mismatch";
  }
  hs.state = { kind: "established", origin };
  return null;
}

export interface CaptionTrack {
  lang: string;
  label: string;
  forced: boolean;
  isDefault: boolean;
}

export function selectCaptionTrack(
  tracks: CaptionTrack[],
  preferred: string[],
): CaptionTrack | null {
  for (const want of preferred) {
    const exact = tracks.find((t) => t.lang.toLowerCase() === want.toLowerCase());
    if (exact) return exact;
    const prefix = want.split("-")[0];
    const byPrefix = tracks.find((t) => t.lang.split("-")[0] === prefix);
    if (byPrefix) return byPrefix;
  }
  return tracks.find((t) => t.forced) ?? tracks.find((t) => t.isDefault) ?? tracks[0] ?? null;
}

export function presentationPlan(
  wantFullscreen: boolean,
  wantPip: boolean,
  allowFullscreen: boolean,
  pipSupported: boolean,
): string[] {
  const steps: string[] = [];
  if (wantFullscreen) {
    if (allowFullscreen) steps.push("request_fullscreen_on_player_element");
    else steps.push("fullscreen_blocked_by_embed_allow_named", "offer_open_in_new_tab");
  }
  if (wantPip) steps.push(pipSupported ? "request_picture_in_picture" : "pip_unsupported_named");
  if (steps.length === 0) steps.push("inline_playback");
  return steps;
}

export interface EditOp {
  node: string;
  field: string;
  before: string;
  after: string;
}

export interface EditTransaction {
  label: string;
  ops: EditOp[];
  author: string;
  atMs: number;
}

export function transactionDiff(tx: EditTransaction): string[] {
  return [...tx.ops]
    .sort((a, b) => a.node.localeCompare(b.node) || a.field.localeCompare(b.field))
    .map((op) => `${op.node}.${op.field}: ${op.before} -> ${op.after}`);
}

export function transactionConflicts(a: EditTransaction, b: EditTransaction): string[] {
  const out = new Set<string>();
  for (const mine of a.ops) {
    for (const theirs of b.ops) {
      if (
        mine.node === theirs.node &&
        mine.field === theirs.field &&
        mine.before === theirs.before &&
        mine.after !== theirs.after
      ) {
        out.add(`${mine.node}.${mine.field}`);
      }
    }
  }
  return [...out].sort();
}

export function snapValue(
  value: number,
  grid: number,
  guides: number[],
  threshold: number,
): { value: number; snappedTo: string | null } {
  let best: { distance: number; target: number; kind: string } | null = null;
  if (grid > 0) {
    const target = Math.round(value / grid) * grid;
    best = { distance: Math.abs(value - target), target, kind: "grid" };
  }
  for (const guide of guides) {
    const distance = Math.abs(value - guide);
    if (!best || distance < best.distance || (distance === best.distance && best.kind === "grid")) {
      best = { distance, target: guide, kind: "guide" };
    }
  }
  if (best && best.distance <= threshold) return { value: best.target, snappedTo: best.kind };
  return { value, snappedTo: null };
}

export function cacheDecision(
  storedEtag: string | null,
  ageMs: number,
  maxAgeMs: number,
  serverStatus: number | null,
  serverEtag: string | null,
): string {
  if (serverStatus === 304) return storedEtag ? "reuse_fresh" : "protocol_error";
  if (serverStatus === 200) {
    return storedEtag && serverEtag && storedEtag === serverEtag ? "reuse_fresh" : "refetch";
  }
  if (serverStatus !== null) return "refetch";
  if (storedEtag && ageMs <= maxAgeMs) return "reuse_fresh";
  return storedEtag ? "revalidate" : "refetch";
}

export interface DeliveryAsset {
  id: string;
  bytes: number;
  firstFrame: boolean;
  depth: number;
}

export function deliveryOrder(assets: DeliveryAsset[]): string[] {
  return [...assets]
    .sort(
      (a, b) =>
        Number(b.firstFrame) - Number(a.firstFrame) ||
        a.depth - b.depth ||
        a.bytes - b.bytes ||
        a.id.localeCompare(b.id),
    )
    .map((a) => a.id);
}

export function prefetchPlan(assets: DeliveryAsset[], budgetBytes: number, saveData: boolean): string[] {
  if (saveData) return [];
  let spent = 0;
  const out: string[] = [];
  for (const id of deliveryOrder(assets)) {
    const asset = assets.find((a) => a.id === id);
    if (!asset || asset.firstFrame) continue;
    if (spent + asset.bytes <= budgetBytes) {
      spent += asset.bytes;
      out.push(id);
    }
  }
  return out;
}

export function signedUrlState(expiresAtMs: number, nowMs: number, skewMs: number): string {
  if (nowMs + skewMs < expiresAtMs) return "usable";
  if (nowMs < expiresAtMs) return "expiring_resign_soon";
  return "expired_resign";
}

export type StorageClass = "project" | "asset" | "derived" | "operational";

export interface StoredItem {
  key: string;
  bytes: number;
  storageClass: StorageClass;
  lastUsedMs: number;
  pinned: boolean;
}

const EVICTION_RANK: Record<StorageClass, number> = {
  derived: 0,
  operational: 1,
  asset: 2,
  project: 3,
};

export function evictionPlan(
  items: StoredItem[],
  needBytes: number,
): { keys: string[]; freed: number } {
  const candidates = items
    .filter((i) => !i.pinned && i.storageClass !== "project")
    .sort(
      (a, b) =>
        EVICTION_RANK[a.storageClass] - EVICTION_RANK[b.storageClass] ||
        a.lastUsedMs - b.lastUsedMs ||
        a.key.localeCompare(b.key),
    );
  const keys: string[] = [];
  let freed = 0;
  for (const item of candidates) {
    if (freed >= needBytes) break;
    freed += item.bytes;
    keys.push(item.key);
  }
  return { keys, freed };
}

export function storageMigrationPlan(from: number, to: number): string[] | { error: string } {
  if (from === to) return [];
  if (to < from) return { error: "wf_storage_downgrade_export_first" };
  const steps: Array<[number, string]> = [
    [2, "v2_add_asset_hash_index"],
    [3, "v3_split_project_and_asset_stores"],
    [4, "v4_add_resume_and_caption_stores"],
    [5, "v5_encrypt_operational_store"],
  ];
  const plan = steps.filter(([v]) => v > from && v <= to).map(([, name]) => name);
  if (plan.length !== to - from) return { error: "wf_storage_migration_gap" };
  return plan;
}
