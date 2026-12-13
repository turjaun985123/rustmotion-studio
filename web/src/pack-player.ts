// Mega pack (Plan 3 domain F): player state, embed protocol,
// asset cache/streaming models — TypeScript mirror of the Rust
// pack_player/pack_embed/pack_assets logic. Pure, no DOM.
// Erasable type syntax only (Node type-stripping compatible).

export type PlayerState =
  | "idle"
  | "loading"
  | "ready"
  | "playing"
  | "paused"
  | "seeking"
  | "buffering"
  | "ended"
  | "error";

export type PlayerCommand =
  | "load"
  | "play"
  | "pause"
  | "seek"
  | "buffer-start"
  | "buffer-end"
  | "ended"
  | "fail"
  | "reset";

export interface Player {
  state: PlayerState;
  positionMs: number;
  durationMs: number;
  loop: boolean;
  muted: boolean;
  volume: number;
  rate: number;
  wasPlaying: boolean;
  captionsEnabled: boolean;
}

export function newPlayer(): Player {
  return {
    state: "idle",
    positionMs: 0,
    durationMs: 0,
    loop: false,
    muted: false,
    volume: 1,
    rate: 1,
    wasPlaying: false,
    captionsEnabled: false,
  };
}

// Returns the new state, or null for an invalid transition
// (state is left unchanged; caller surfaces the typed error).
export function applyCommand(p: Player, cmd: PlayerCommand): PlayerState | null {
  const s = p.state;
  let next: PlayerState | null = null;
  if (cmd === "reset") next = "idle";
  else if (cmd === "fail") next = "error";
  else if (cmd === "load" && (s === "idle" || s === "ended" || s === "error")) next = "loading";
  else if (cmd === "play" && (s === "ready" || s === "paused")) next = "playing";
  else if (cmd === "play" && s === "ended") {
    p.positionMs = 0;
    next = "playing";
  } else if (cmd === "pause" && s === "playing") next = "paused";
  else if (cmd === "seek" && (s === "playing" || s === "paused" || s === "ready")) {
    p.wasPlaying = s === "playing";
    next = "seeking";
  } else if (cmd === "buffer-end" && s === "seeking") next = p.wasPlaying ? "playing" : "paused";
  else if (cmd === "buffer-start" && s === "playing") {
    p.wasPlaying = true;
    next = "buffering";
  } else if (cmd === "buffer-end" && s === "buffering") next = "playing";
  else if (cmd === "ended" && s === "playing") {
    if (p.loop) {
      p.positionMs = 0;
      next = "playing";
    } else {
      p.positionMs = p.durationMs;
      next = "ended";
    }
  }
  if (next === null) return null;
  p.state = next;
  return next;
}

export function loaded(p: Player, durationMs: number): boolean {
  if (p.state !== "loading") return false;
  p.durationMs = durationMs;
  p.positionMs = 0;
  p.state = "ready";
  return true;
}

export function tick(p: Player, deltaMs: number): void {
  if (p.state !== "playing") return;
  const next = p.positionMs + deltaMs * p.rate;
  if (p.durationMs > 0 && next >= p.durationMs) {
    applyCommand(p, "ended");
  } else {
    p.positionMs = next;
  }
}

export function keyAction(key: string): string | null {
  switch (key) {
    case " ":
    case "k":
      return "toggle-play";
    case "ArrowLeft":
    case "j":
      return "seek-back";
    case "ArrowRight":
    case "l":
      return "seek-forward";
    case "m":
      return "toggle-mute";
    case "c":
      return "toggle-captions";
    case "f":
      return "toggle-fullscreen";
    default:
      return null;
  }
}

// Embed protocol validation (mirror of pack_embed).
export const EMBED_PROTOCOL_MAJOR = 1;

export interface EmbedMessage {
  protocolMajor: number;
  nonce: string;
  command: string;
  volumePercent?: number;
}

export interface EmbedPolicy {
  allowedOrigins: string[];
  expectedNonce: string;
  allowAutoplayCommand: boolean;
}

export function validateEmbed(
  policy: EmbedPolicy,
  origin: string,
  msg: EmbedMessage,
): { accept: boolean; code?: string } {
  if (!policy.allowedOrigins.includes(origin)) {
    return { accept: false, code: "EMBED_ORIGIN_DENIED" };
  }
  if (msg.protocolMajor !== EMBED_PROTOCOL_MAJOR) {
    return { accept: false, code: "EMBED_PROTOCOL_MAJOR" };
  }
  if (msg.nonce !== policy.expectedNonce) {
    return { accept: false, code: "EMBED_NONCE_MISMATCH" };
  }
  if (msg.command === "play" && !policy.allowAutoplayCommand) {
    return { accept: false, code: "EMBED_AUTOPLAY_DENIED" };
  }
  if (
    msg.command === "set-volume" &&
    (msg.volumePercent === undefined || msg.volumePercent < 0 || msg.volumePercent > 100)
  ) {
    return { accept: false, code: "EMBED_VOLUME_RANGE" };
  }
  return { accept: true };
}

// Asset streaming/cache models (mirror of pack_assets).
export interface ByteRange {
  start: number;
  endInclusive: number;
}

export function streamPlan(total: number, chunkBytes: number, alreadyHave: number): ByteRange[] {
  if (total === 0 || alreadyHave >= total) return [];
  const chunk = Math.max(1, chunkBytes);
  const ranges: ByteRange[] = [];
  let start = alreadyHave;
  while (start < total) {
    const end = Math.min(start + chunk - 1, total - 1);
    ranges.push({ start, endInclusive: end });
    start = end + 1;
  }
  return ranges;
}

export function retryDelayMs(
  attempt: number,
  baseMs: number,
  capMs: number,
  seed: number,
): number {
  const exp = baseMs * 2 ** Math.min(20, attempt);
  const capped = Math.min(exp, Math.max(capMs, baseMs));
  const jitter = capped > 0 ? ((seed * 2654435761) >>> 16) % (Math.floor(capped / 4) + 1) : 0;
  return capped + jitter;
}

export interface CacheEntry {
  key: string;
  bytes: number;
  version: number;
  lastUsedMs: number;
  pinned: boolean;
}

// LRU eviction plan: keys to evict so `incoming` fits the cap.
// Pinned entries are never evicted; fits=false means degrade.
export function planEviction(
  entries: CacheEntry[],
  capBytes: number,
  key: string,
  incoming: number,
): { evictKeys: string[]; fits: boolean; bytesAfter: number } {
  const used = entries.reduce((sum, e) => sum + e.bytes, 0);
  const replaced = entries.find((e) => e.key === key)?.bytes ?? 0;
  let projected = used - replaced + incoming;
  const evictKeys: string[] = [];
  if (projected > capBytes) {
    const candidates = entries
      .filter((e) => !e.pinned && e.key !== key)
      .sort((a, b) => a.lastUsedMs - b.lastUsedMs || a.key.localeCompare(b.key));
    for (const c of candidates) {
      if (projected <= capBytes) break;
      projected -= c.bytes;
      evictKeys.push(c.key);
    }
  }
  return { evictKeys, fits: projected <= capBytes, bytesAfter: projected };
}
