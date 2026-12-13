// Wave 20: production finishing helpers for the editor Export
// panel. Pure functions (unit-tested); mirrors the Rust
// delivery profiles in rm-encoding::finishing.

export interface DeliveryPreset {
  name: string;
  kind: string;
  width: number | null;
  height: number | null;
  codec: string;
  container: string;
  loudness: string | null;
  alpha: boolean;
  description: string;
}

export const DELIVERY_PRESETS: DeliveryPreset[] = [
  { name: "preview", kind: "preview", width: 640, height: 360, codec: "h264", container: "mp4", loudness: null, alpha: false, description: "Fast low-res preview" },
  { name: "draft", kind: "draft", width: 960, height: 540, codec: "h264", container: "mp4", loudness: null, alpha: false, description: "Draft review encode" },
  { name: "review", kind: "review", width: 1280, height: 720, codec: "h264", container: "mp4", loudness: "youtube", alpha: false, description: "Review proxy with soft subtitles" },
  { name: "final", kind: "final", width: null, height: null, codec: "h264", container: "mp4", loudness: "youtube", alpha: false, description: "Final delivery at project size, two-pass" },
  { name: "archival", kind: "archival", width: null, height: null, codec: "prores", container: "mov", loudness: null, alpha: false, description: "ProRes 4444 archival master (MOV)" },
  { name: "alpha-overlay", kind: "archival", width: null, height: null, codec: "prores", container: "mov", loudness: null, alpha: true, description: "ProRes 4444 with alpha for overlays" },
  { name: "youtube-1080p", kind: "social", width: 1920, height: 1080, codec: "h264", container: "mp4", loudness: "youtube", alpha: false, description: "YouTube 16:9 1080p, -14 LUFS" },
  { name: "youtube-4k", kind: "social", width: 3840, height: 2160, codec: "hevc", container: "mp4", loudness: "youtube", alpha: false, description: "YouTube 16:9 4K HEVC" },
  { name: "reels-9x16", kind: "social", width: 1080, height: 1920, codec: "h264", container: "mp4", loudness: "youtube", alpha: false, description: "Instagram Reels vertical 9:16" },
  { name: "tiktok-9x16", kind: "social", width: 1080, height: 1920, codec: "h264", container: "mp4", loudness: "youtube", alpha: false, description: "TikTok vertical 9:16" },
  { name: "shorts-9x16", kind: "social", width: 1080, height: 1920, codec: "h264", container: "mp4", loudness: "youtube", alpha: false, description: "YouTube Shorts vertical 9:16" },
  { name: "square-1x1", kind: "social", width: 1080, height: 1080, codec: "h264", container: "mp4", loudness: "youtube", alpha: false, description: "Square 1:1 feed video" },
  { name: "podcast-video", kind: "social", width: 1920, height: 1080, codec: "h264", container: "mp4", loudness: "podcast", alpha: false, description: "Podcast video, -16 LUFS" },
  { name: "broadcast", kind: "broadcast", width: 1920, height: 1080, codec: "hevc", container: "mp4", loudness: "broadcast-ebu", alpha: false, description: "Broadcast HEVC, EBU R128 -23 LUFS" },
  { name: "web", kind: "web", width: 1280, height: 720, codec: "vp9", container: "webm", loudness: "youtube", alpha: false, description: "Web VP9/WebM" },
  { name: "mobile", kind: "mobile", width: 1280, height: 720, codec: "h264", container: "mp4", loudness: "youtube", alpha: false, description: "Mobile 720p, small file" },
  { name: "low-resource", kind: "draft", width: 640, height: 360, codec: "h264", container: "mp4", loudness: null, alpha: false, description: "Software-rendering friendly export" },
];

export const LOUDNESS_TARGETS = [
  { name: "youtube", lufs: -14, truePeak: -1.5 },
  { name: "podcast", lufs: -16, truePeak: -1 },
  { name: "broadcast-ebu", lufs: -23, truePeak: -1 },
  { name: "broadcast-atsc", lufs: -24, truePeak: -2 },
] as const;

export function presetByName(name: string): DeliveryPreset | undefined {
  return DELIVERY_PRESETS.find((preset) => preset.name === name);
}

export function aspectLabel(preset: DeliveryPreset): string {
  if (!preset.width || !preset.height) return "project size";
  const ratio = preset.width / preset.height;
  if (Math.abs(ratio - 16 / 9) < 0.01) return "16:9";
  if (Math.abs(ratio - 9 / 16) < 0.01) return "9:16";
  if (Math.abs(ratio - 1) < 0.01) return "1:1";
  return `${preset.width}x${preset.height}`;
}

export function exportCommand(
  projectName: string,
  presetName: string,
  range: string,
): string {
  const preset = presetByName(presetName) ?? DELIVERY_PRESETS[3];
  const output = `output/${projectName}-${preset.name}.${preset.container}`;
  const rangeArg = range && range !== "all" ? ` --range ${range}` : "";
  return `rustmotion finish export projects/examples/${projectName} --preset ${preset.name}${rangeArg} --output ${output} --force-fallback-adapter`;
}

export function batchCommand(projectName: string, presetNames: string[]): string {
  return `rustmotion finish batch projects/examples/${projectName} --presets ${presetNames.join(",")} --languages bn,en --output-dir output/batch --force-fallback-adapter`;
}

/** Visible-cluster count: Bangla conjuncts count once. */
export function visibleCharCount(text: string): number {
  return [...text].filter(
    (char) =>
      !/[\u0300-\u036F\u0981-\u0983\u09BC\u09BE-\u09C4\u09C7-\u09C8\u09CB-\u09CD\u09D7\u200C-\u200D]/.test(
        char,
      ),
  ).length;
}

export function captionCps(text: string, seconds: number): number {
  if (seconds <= 0) return Number.POSITIVE_INFINITY;
  return visibleCharCount(text.replace(/\n/g, " ")) / seconds;
}

export function captionVerdict(cps: number, maxCps = 20): "ok" | "fast" {
  return cps <= maxCps ? "ok" : "fast";
}
