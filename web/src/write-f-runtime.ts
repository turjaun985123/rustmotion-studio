// Write-all domain F (F09-F12): TypeScript mirror of
// crates/rm-web/src/write_f_runtime.rs pure logic. Erasable
// type syntax only. Code-exists, unverified (write-only).

export type TaskKind = "parse" | "simulate" | "render" | "encode" | "thumbnail";

export function workerEligible(kind: TaskKind): boolean {
  return kind !== "encode";
}

export interface PoolTask {
  id: number;
  kind: TaskKind;
  priority: number;
  payloadBytes: number;
  affinity: number | null;
  deadlineMs: number | null;
}

export interface WorkerSlot {
  id: number;
  busyWith: number | null;
  completed: number;
  failed: number;
  lastHeartbeatMs: number;
}

export interface WorkerPool {
  slots: WorkerSlot[];
  queue: PoolTask[];
  queueCap: number;
}

export function newWorkerPool(slotCount: number, queueCap: number, nowMs: number): WorkerPool {
  return {
    slots: Array.from({ length: slotCount }, (_, id) => ({
      id,
      busyWith: null,
      completed: 0,
      failed: 0,
      lastHeartbeatMs: nowMs,
    })),
    queue: [],
    queueCap,
  };
}

export function poolSubmit(pool: WorkerPool, task: PoolTask): string | null {
  if (!workerEligible(task.kind)) return "wf_worker_main_thread_only";
  if (pool.queue.length >= pool.queueCap) return "wf_worker_queue_full_backpressure";
  pool.queue.push(task);
  pool.queue.sort((a, b) => a.priority - b.priority || a.id - b.id);
  return null;
}

export function poolDispatch(pool: WorkerPool): Array<[number, number]> {
  const assigned: Array<[number, number]> = [];
  const remaining: PoolTask[] = [];
  for (const task of pool.queue) {
    let slot: WorkerSlot | undefined;
    if (task.affinity !== null) {
      slot = pool.slots.find((s) => s.id === task.affinity && s.busyWith === null);
    } else {
      slot = pool.slots
        .filter((s) => s.busyWith === null)
        .sort((a, b) => a.completed - b.completed || a.id - b.id)[0];
    }
    if (slot) {
      slot.busyWith = task.id;
      assigned.push([task.id, slot.id]);
    } else {
      remaining.push(task);
    }
  }
  pool.queue = remaining;
  return assigned;
}

export function workerRestartDecision(restarts: number, nowMs: number, lastRestartMs: number): string {
  if (restarts >= 3) return "fallback_main_thread_named";
  const backoff = 250 << Math.min(restarts, 4);
  return nowMs - lastRestartMs < backoff ? "wait_backoff" : "restart_now";
}

export interface MobileProbe {
  deviceMemoryGib: number;
  hardwareConcurrency: number;
  dpr: number;
  screenWidthCss: number;
  saveData: boolean;
  batteryFraction: number | null;
  charging: boolean;
}

export function classifyDevice(probe: MobileProbe): string {
  if (probe.deviceMemoryGib <= 2 || probe.hardwareConcurrency <= 4) return "low";
  if (probe.deviceMemoryGib <= 4 || probe.hardwareConcurrency <= 6) return "mid";
  return "high";
}

const TIER_ORDER = ["low", "medium", "high", "ultra"];

export function stepDownTier(tier: string): string {
  const i = TIER_ORDER.indexOf(tier);
  return TIER_ORDER[Math.max(0, i - 1)] ?? "low";
}

export function mobileStartPlan(probe: MobileProbe): {
  tier: string;
  dprCap: number;
  notes: string[];
} {
  const notes: string[] = [];
  const cls = classifyDevice(probe);
  let tier = cls === "low" ? "low" : cls === "mid" ? "medium" : "high";
  const cap = cls === "low" ? 1.5 : cls === "mid" ? 2.0 : 3.0;
  if (probe.saveData) {
    tier = stepDownTier(tier);
    notes.push("save_data_lowered_tier");
  }
  if (probe.batteryFraction !== null && probe.batteryFraction < 0.2 && !probe.charging) {
    tier = stepDownTier(tier);
    notes.push("low_battery_lowered_tier");
  }
  return { tier, dprCap: Math.min(probe.dpr, cap), notes };
}

export function thermalCap(level: string): { tier: string; fps: number } {
  switch (level) {
    case "fair":
      return { tier: "high", fps: 60 };
    case "serious":
      return { tier: "medium", fps: 30 };
    case "critical":
      return { tier: "low", fps: 24 };
    default:
      return { tier: "ultra", fps: 60 };
  }
}

export interface FocusItem {
  id: string;
  disabled: boolean;
  hidden: boolean;
}

export function nextFocus(items: FocusItem[], current: string | null, backwards: boolean): string | null {
  const order = items.filter((i) => !i.disabled && !i.hidden).map((i) => i.id);
  if (order.length === 0) return null;
  const pos = current === null ? -1 : order.indexOf(current);
  if (pos < 0) return backwards ? order[order.length - 1] : order[0];
  const next = backwards
    ? pos === 0
      ? order.length - 1
      : pos - 1
    : (pos + 1) % order.length;
  return order[next];
}

export function shortcutConflicts(
  shortcuts: Array<{ chord: string; action: string; scope: string }>,
): string[] {
  const reserved = ["ctrl+t", "ctrl+w", "ctrl+n", "ctrl+shift+t"];
  const problems = new Set<string>();
  shortcuts.forEach((a, i) => {
    if (reserved.includes(a.chord)) problems.add(`reserved:${a.chord}`);
    for (const b of shortcuts.slice(i + 1)) {
      if (a.chord === b.chord && (a.scope === b.scope || a.scope === "global" || b.scope === "global")) {
        problems.add(`conflict:${a.chord}:${a.action}:${b.action}`);
      }
    }
  });
  return [...problems].sort();
}

export function motionPolicy(prefersReducedMotion: boolean, saveData: boolean): {
  transitionMs: number;
  autoplay: boolean;
  parallax: boolean;
  cameraShake: boolean;
} {
  if (prefersReducedMotion) {
    return { transitionMs: 0, autoplay: false, parallax: false, cameraShake: false };
  }
  if (saveData) return { transitionMs: 120, autoplay: false, parallax: true, cameraShake: true };
  return { transitionMs: 240, autoplay: true, parallax: true, cameraShake: true };
}

export function sceneSummary(
  title: string,
  caption: string | null,
  visibleObjects: string[],
  positionMs: number,
  durationMs: number,
): string {
  const parts = [`${title}.`];
  if (durationMs > 0) parts.push(`${Math.floor(positionMs / 1000)} of ${Math.floor(durationMs / 1000)} seconds.`);
  if (caption) parts.push(`Caption: ${caption}`);
  if (visibleObjects.length > 0) parts.push(`Visible: ${visibleObjects.join(", ")}.`);
  return parts.join(" ");
}

export function originAllowed(origin: string, allowlist: string[]): boolean {
  for (const pattern of allowlist) {
    if (pattern === origin) return true;
    if (pattern.startsWith("https://*.")) {
      const rest = pattern.slice("https://*.".length);
      if (origin.startsWith("https://")) {
        const host = origin.slice("https://".length);
        const suffix = `.${rest}`;
        if (host.endsWith(suffix)) {
          const label = host.slice(0, host.length - suffix.length);
          if (label !== "" && !label.includes(".") && !label.includes("/")) return true;
        }
      }
    }
  }
  return false;
}

export function parseCspViolation(
  directive: string,
  blockedUri: string,
  disposition: string,
): { directive: string; blockedOrigin: string; disposition: string } {
  const idx = blockedUri.indexOf("://");
  let blockedOrigin: string;
  if (idx >= 0) {
    const rest = blockedUri.slice(idx + 3);
    const host = rest.split("/")[0];
    blockedOrigin = `${blockedUri.slice(0, idx)}://${host}`;
  } else {
    blockedOrigin = blockedUri.split(/[/?#]/)[0] || "inline";
  }
  return { directive, blockedOrigin, disposition };
}

export function sandboxAudit(tokens: string[], sameOriginEmbed: boolean): string[] {
  const problems: string[] = [];
  if (sameOriginEmbed && tokens.includes("allow-scripts") && tokens.includes("allow-same-origin")) {
    problems.push("wf_sandbox_escape_same_origin");
  }
  if (tokens.includes("allow-top-navigation")) problems.push("wf_sandbox_top_navigation");
  if (tokens.includes("allow-popups-to-escape-sandbox")) problems.push("wf_sandbox_popup_escape");
  return problems;
}

export interface RateLimiter {
  capacity: number;
  refillPerMs: number;
  tokens: number;
  lastMs: number;
}

export function newRateLimiter(capacity: number, refillPerSecond: number, nowMs: number): RateLimiter {
  return { capacity, refillPerMs: refillPerSecond / 1000, tokens: capacity, lastMs: nowMs };
}

export function rateLimiterTryTake(limiter: RateLimiter, nowMs: number, cost: number): boolean {
  const elapsed = Math.max(0, nowMs - limiter.lastMs);
  limiter.tokens = Math.min(limiter.capacity, limiter.tokens + elapsed * limiter.refillPerMs);
  limiter.lastMs = nowMs;
  if (limiter.tokens >= cost) {
    limiter.tokens -= cost;
    return true;
  }
  return false;
}
