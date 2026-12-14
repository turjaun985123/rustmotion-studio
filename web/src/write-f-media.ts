// Write-all domain F (F17-F20): TypeScript mirror of
// crates/rm-web/src/write_f_media.rs pure logic. Erasable
// type syntax only. Code-exists, unverified (write-only).

export interface CodecSupport {
  h264: boolean;
  vp9: boolean;
  av1: boolean;
  hevc: boolean;
  aac: boolean;
  opus: boolean;
}

export function chooseCodecs(
  support: CodecSupport,
  saveData: boolean,
): { video: string; audio: string; reason: string } {
  const video = support.av1
    ? "av1"
    : support.vp9
      ? "vp9"
      : support.hevc
        ? "hevc"
        : support.h264
          ? "h264"
          : "none_named";
  const audio = support.opus ? "opus" : support.aac ? "aac" : "none_named";
  const reason =
    video === "none_named" || audio === "none_named"
      ? "no_decodable_codec_named_fallback_poster_captions"
      : saveData
        ? "save_data_efficient_codec_preferred"
        : "most_efficient_decodable_codec";
  return { video, audio, reason };
}

export function captionOffsetEstimate(driftsMs: number[]): number | null {
  if (driftsMs.length === 0) return null;
  const sorted = [...driftsMs].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  if (sorted.length % 2 === 1) return sorted[mid];
  return Math.trunc((sorted[mid - 1] + sorted[mid]) / 2);
}

export function captionSyncVerdict(offsetMs: number): string {
  const abs = Math.abs(offsetMs);
  if (abs <= 80) return "in_sync";
  if (abs <= 250) return "apply_offset_correction";
  return "resync_required_named";
}

export interface StreamLatency {
  captureMs: number;
  encodeMs: number;
  networkMs: number;
  jitterBufferMs: number;
  decodeMs: number;
  presentMs: number;
}

export function streamLatencyTotal(latency: StreamLatency): number {
  return (
    latency.captureMs +
    latency.encodeMs +
    latency.networkMs +
    latency.jitterBufferMs +
    latency.decodeMs +
    latency.presentMs
  );
}

export function streamLatencyClass(latency: StreamLatency): string {
  const total = streamLatencyTotal(latency);
  if (total <= 500) return "interactive";
  if (total <= 2000) return "near_realtime";
  if (total <= 8000) return "broadcast_delay";
  return "too_slow_for_review_named";
}

export function jitterBufferMs(p50JitterMs: number, p95JitterMs: number, capMs: number): number {
  const want = p95JitterMs + Math.floor(p50JitterMs / 2);
  return Math.min(Math.max(40, capMs), Math.max(40, want));
}

export interface AbrRung {
  bitrateKbps: number;
  width: number;
  height: number;
}

export const ABR_LADDER: AbrRung[] = [
  { bitrateKbps: 400, width: 640, height: 360 },
  { bitrateKbps: 900, width: 854, height: 480 },
  { bitrateKbps: 1800, width: 1280, height: 720 },
  { bitrateKbps: 3500, width: 1920, height: 1080 },
  { bitrateKbps: 7000, width: 2560, height: 1440 },
];

export function abrSelect(throughputKbps: number, current: number, sustainedSamples: number): number {
  const usable = Math.floor((throughputKbps * 4) / 5);
  let best = 0;
  ABR_LADDER.forEach((rung, i) => {
    if (rung.bitrateKbps <= usable) best = i;
  });
  if (best < current) return best;
  if (best > current && sustainedSamples >= 3) return current + 1;
  return Math.min(current, ABR_LADDER.length - 1);
}

export interface StreamToken {
  streamId: string;
  scope: string;
  expiresAtMs: number;
}

export function streamTokenAllows(
  token: StreamToken,
  streamId: string,
  action: string,
  nowMs: number,
): string | null {
  if (token.streamId !== streamId) return "wf_stream_token_wrong_stream";
  if (nowMs >= token.expiresAtMs) return "wf_stream_token_expired";
  const allowed =
    token.scope === "publish" ||
    (token.scope === "comment" && (action === "view" || action === "comment")) ||
    (token.scope === "view" && action === "view");
  return allowed ? null : "wf_stream_token_scope_denied";
}

export function reconnectBackoffMs(attempt: number, seed: number): number {
  const base = 500 << Math.min(attempt, 5);
  return Math.min(16000, base + (seed % 250));
}

export interface MatrixTarget {
  browser: string;
  tier: string;
  deviceClass: string;
  required: boolean;
}

export interface MatrixRun {
  target: MatrixTarget;
  passed: boolean;
  ranAtMs: number;
}

export function matrixCoverage(
  targets: MatrixTarget[],
  runs: MatrixRun[],
  nowMs: number,
  maxAgeMs: number,
): { missingRequired: string[]; stale: string[]; failing: string[]; passing: number } {
  const key = (t: MatrixTarget): string => `${t.browser}/${t.tier}/${t.deviceClass}`;
  const coverage = { missingRequired: [] as string[], stale: [] as string[], failing: [] as string[], passing: 0 };
  for (const target of targets) {
    const matching = runs.filter((r) => key(r.target) === key(target));
    const latest = matching.sort((a, b) => b.ranAtMs - a.ranAtMs)[0];
    if (!latest) {
      if (target.required) coverage.missingRequired.push(key(target));
    } else if (nowMs - latest.ranAtMs > maxAgeMs) {
      coverage.stale.push(key(target));
    } else if (latest.passed) {
      coverage.passing += 1;
    } else {
      coverage.failing.push(key(target));
    }
  }
  return coverage;
}

export function flakeVerdict(recentResults: boolean[]): string {
  if (recentResults.length < 4) return "insufficient_history";
  let flips = 0;
  for (let i = 1; i < recentResults.length; i++) {
    if (recentResults[i] !== recentResults[i - 1]) flips += 1;
  }
  const passes = recentResults.filter(Boolean).length;
  if (flips >= 2 && passes > 0 && passes < recentResults.length) return "flaky_quarantine_named";
  if (passes === recentResults.length) return "stable_pass";
  if (passes === 0) return "stable_fail_real_bug";
  return "watch";
}

export function perfRegressionVerdict(
  baselineP95Ms: number,
  candidateP95Ms: number,
  samples: number,
): string {
  if (samples < 30) return "insufficient_samples_named";
  if (baselineP95Ms <= 0) return "no_baseline_named";
  const ratio = candidateP95Ms / baselineP95Ms;
  if (ratio > 1.1) return "regression_over_10pct";
  if (ratio < 0.9) return "improvement_over_10pct";
  return "within_noise_band";
}

export function deploymentCacheHeader(path: string, fingerprinted: boolean): string {
  if (path.endsWith("sw.js") || path.endsWith("service-worker.js")) return "no-cache";
  if (fingerprinted) return "public, max-age=31536000, immutable";
  if (path.endsWith(".html") || path.endsWith("/")) return "no-cache";
  if (path.startsWith("/api/")) return "no-store";
  if (path.endsWith(".wasm")) return "public, max-age=86400, stale-while-revalidate=604800";
  return "public, max-age=3600";
}

export function precacheDiff(
  oldManifest: Record<string, string>,
  newManifest: Record<string, string>,
): { fetch: string[]; reuse: string[]; delete: string[] } {
  const diff = { fetch: [] as string[], reuse: [] as string[], delete: [] as string[] };
  for (const [path, hash] of Object.entries(newManifest)) {
    if (oldManifest[path] === hash) diff.reuse.push(path);
    else diff.fetch.push(path);
  }
  for (const path of Object.keys(oldManifest)) {
    if (!(path in newManifest)) diff.delete.push(path);
  }
  return diff;
}

export const ALLOWED_EVENT_FIELDS = [
  "event",
  "tier",
  "quality",
  "duration_bucket_ms",
  "error_code",
  "browser_family",
  "device_class",
  "version",
];

export function validateObservabilityEvent(fields: Record<string, string>): string[] {
  const problems: string[] = [];
  for (const key of Object.keys(fields)) {
    if (!ALLOWED_EVENT_FIELDS.includes(key)) problems.push(`field_not_allowlisted:${key}`);
  }
  if (!("event" in fields)) problems.push("missing_event_name");
  if ("duration_bucket_ms" in fields && !/^\d+$/.test(fields.duration_bucket_ms)) {
    problems.push("duration_not_bucketed_number");
  }
  return problems;
}

export function bucketDurationMs(ms: number): number {
  if (ms <= 10) return 10;
  if (ms <= 50) return 50;
  if (ms <= 100) return 100;
  if (ms <= 250) return 250;
  if (ms <= 500) return 500;
  if (ms <= 1000) return 1000;
  if (ms <= 2500) return 2500;
  if (ms <= 5000) return 5000;
  return 10000;
}

export function rolloutDecision(
  currentPercent: number,
  errorRatio: number,
  baselineErrorRatio: number,
): string {
  if (errorRatio > baselineErrorRatio * 2 + 0.001) return "rollback_previous_version";
  if (currentPercent >= 100) return "fully_rolled_out";
  return "advance_next_stage";
}
