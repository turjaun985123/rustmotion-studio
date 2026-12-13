// Mega pack (Plan 3 domain F): XR pose/input and live-stream
// models — TypeScript mirror of the Rust pack_xr logic. Pure
// math/state only; NO device claim (nothing here proves a
// headset or WebXR session works). Erasable type syntax only.

export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface Quat {
  x: number;
  y: number;
  z: number;
  w: number;
}

export const IDENTITY_QUAT: Quat = { x: 0, y: 0, z: 0, w: 1 };

export function vecLength(v: Vec3): number {
  return Math.sqrt(v.x * v.x + v.y * v.y + v.z * v.z);
}

export function vecLerp(a: Vec3, b: Vec3, t: number): Vec3 {
  const c = Math.min(1, Math.max(0, t));
  return {
    x: a.x + (b.x - a.x) * c,
    y: a.y + (b.y - a.y) * c,
    z: a.z + (b.z - a.z) * c,
  };
}

export function quatNormalize(q: Quat): Quat {
  const l = Math.sqrt(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
  if (l === 0) return { ...IDENTITY_QUAT };
  return { x: q.x / l, y: q.y / l, z: q.z / l, w: q.w / l };
}

export function quatSlerp(aIn: Quat, bIn: Quat, tIn: number): Quat {
  const a = quatNormalize(aIn);
  let b = quatNormalize(bIn);
  let dot = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;
  if (dot < 0) {
    b = { x: -b.x, y: -b.y, z: -b.z, w: -b.w };
    dot = -dot;
  }
  const t = Math.min(1, Math.max(0, tIn));
  if (dot > 0.9995) {
    return quatNormalize({
      x: a.x + (b.x - a.x) * t,
      y: a.y + (b.y - a.y) * t,
      z: a.z + (b.z - a.z) * t,
      w: a.w + (b.w - a.w) * t,
    });
  }
  const theta = Math.acos(Math.min(1, Math.max(-1, dot)));
  const sinTheta = Math.sin(theta);
  const wa = Math.sin((1 - t) * theta) / sinTheta;
  const wb = Math.sin(t * theta) / sinTheta;
  return {
    x: a.x * wa + b.x * wb,
    y: a.y * wa + b.y * wb,
    z: a.z * wa + b.z * wb,
    w: a.w * wa + b.w * wb,
  };
}

export interface Pose {
  position: Vec3;
  orientation: Quat;
  atMs: number;
  tracked: boolean;
}

export function poseVelocityTo(a: Pose, b: Pose): Vec3 {
  const dt = b.atMs - a.atMs;
  if (dt <= 0) return { x: 0, y: 0, z: 0 };
  const s = 1000 / dt;
  return {
    x: (b.position.x - a.position.x) * s,
    y: (b.position.y - a.position.y) * s,
    z: (b.position.z - a.position.z) * s,
  };
}

// Predict ahead for display latency, speed-clamped so a
// tracking glitch cannot fling the view.
export function predictPose(prev: Pose, current: Pose, aheadMs: number, maxSpeedMps: number): Pose {
  let v = poseVelocityTo(prev, current);
  const speed = vecLength(v);
  if (speed > maxSpeedMps && speed > 0) {
    const s = maxSpeedMps / speed;
    v = { x: v.x * s, y: v.y * s, z: v.z * s };
  }
  const dt = aheadMs / 1000;
  return {
    position: {
      x: current.position.x + v.x * dt,
      y: current.position.y + v.y * dt,
      z: current.position.z + v.z * dt,
    },
    orientation: current.orientation,
    atMs: current.atMs + aheadMs,
    tracked: current.tracked,
  };
}

export interface XrCapabilities {
  webxrPresent: boolean;
  immersiveVr: boolean;
  immersiveAr: boolean;
  localFloor: boolean;
  boundedFloor: boolean;
  handTracking: boolean;
}

export interface XrDecision {
  mode: "inline" | "immersive-vr" | "immersive-ar" | null;
  referenceSpace: "viewer" | "local" | "local-floor" | "bounded-floor";
  reasons: string[];
}

export function decideXrSession(caps: XrCapabilities, preferAr: boolean): XrDecision {
  const reasons: string[] = [];
  if (!caps.webxrPresent) {
    reasons.push("navigator.xr not present");
    return { mode: null, referenceSpace: "viewer", reasons };
  }
  let mode: XrDecision["mode"];
  if (preferAr && caps.immersiveAr) mode = "immersive-ar";
  else if (caps.immersiveVr) mode = "immersive-vr";
  else if (caps.immersiveAr) mode = "immersive-ar";
  else {
    reasons.push("no immersive mode supported; inline only");
    mode = "inline";
  }
  const referenceSpace = caps.boundedFloor
    ? "bounded-floor"
    : caps.localFloor
      ? "local-floor"
      : "local";
  return { mode, referenceSpace, reasons };
}

export function stickWithDeadzone(
  stick: [number, number],
  deadzone: number,
): [number, number] {
  const [x, y] = stick;
  const mag = Math.sqrt(x * x + y * y);
  if (mag <= deadzone || mag === 0) return [0, 0];
  const scaled = Math.min(1, (mag - deadzone) / (1 - deadzone)) / mag;
  return [x * scaled, y * scaled];
}

export function buttonEdges(prev: number, current: number): { pressed: number; released: number } {
  return { pressed: current & ~prev, released: prev & ~current };
}

export function insideBounds(
  point: Vec3,
  halfExtents: [number, number],
  marginM: number,
): boolean {
  return (
    Math.abs(point.x) <= Math.max(0, halfExtents[0] - marginM) &&
    Math.abs(point.z) <= Math.max(0, halfExtents[1] - marginM)
  );
}

// Live-stream latency/bitrate model (F18).
export type StreamHealth = "healthy" | "degraded" | "over-budget";

export function streamHealth(
  targetLatencyMs: number,
  maxLatencyMs: number,
  observedLatencyMs: number,
  droppedFrames: number,
  totalFrames: number,
): StreamHealth {
  if (observedLatencyMs > maxLatencyMs) return "over-budget";
  const dropRate = totalFrames === 0 ? 0 : droppedFrames / totalFrames;
  if (observedLatencyMs > targetLatencyMs || dropRate > 0.02) return "degraded";
  return "healthy";
}

export function adaptBitrate(
  currentKbps: number,
  health: StreamHealth,
  minKbps: number,
  maxKbps: number,
): number {
  let next: number;
  if (health === "over-budget") next = Math.floor(currentKbps / 2);
  else if (health === "degraded") next = Math.floor((currentKbps * 3) / 4);
  else next = currentKbps + Math.floor(currentKbps / 4);
  return Math.min(Math.max(minKbps, maxKbps), Math.max(Math.max(1, minKbps), next));
}
