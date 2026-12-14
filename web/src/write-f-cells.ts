// Write-all domain F: remaining-cell index mirror of
// crates/rm-web/src/write_f_cells.rs. Erasable type syntax
// only. Claims and counts nothing (write-only phase).

export const COUNTED_DIMS = [
  "D01", "D03", "D06", "D09", "D10", "D11",
  "D17", "D21", "D24", "D26", "D30", "D34",
];

export const REMAINING_DIMS = [
  "D02", "D04", "D05", "D07", "D08", "D12", "D13", "D14", "D15", "D16",
  "D18", "D19", "D20", "D22", "D23", "D25", "D27", "D28", "D29", "D31",
  "D32", "D33", "D35", "D36", "D37", "D38", "D39", "D40", "D41", "D42",
  "D43", "D44", "D45", "D46", "D47", "D48", "D49", "D50",
];

export interface WorkstreamIndex {
  id: string;
  title: string;
  base: number;
  module: string;
  hostProof: string;
}

export const WORKSTREAMS: WorkstreamIndex[] = [
  { id: "F01", title: "WASM core", base: 7001, module: "write-f-core", hostProof: "wasm build + size report + browser load proof" },
  { id: "F02", title: "WebGPU runtime", base: 7051, module: "write-f-core", hostProof: "WebGPU pixels on a real adapter (unproven in CI)" },
  { id: "F03", title: "WebGL2 fallback", base: 7101, module: "write-f-core", hostProof: "fallback comparison report on real browsers" },
  { id: "F04", title: "JS/TS API", base: 7151, module: "write-f-core", hostProof: "typed reference generation + package exports wiring" },
  { id: "F05", title: "Embed/player", base: 7201, module: "write-f-player", hostProof: "embeddable demo in a real host page" },
  { id: "F06", title: "Browser editor", base: 7251, module: "write-f-player", hostProof: "browser editor acceptance flow" },
  { id: "F07", title: "Asset delivery", base: 7301, module: "write-f-player", hostProof: "HTTP integration suite + real CDN behaviour" },
  { id: "F08", title: "Storage and caching", base: 7351, module: "write-f-player", hostProof: "OPFS/IndexedDB lifecycle tests in browser" },
  { id: "F09", title: "Web workers", base: 7401, module: "write-f-runtime", hostProof: "worker host wiring + benchmark + failure tests" },
  { id: "F10", title: "Mobile performance", base: 7451, module: "write-f-runtime", hostProof: "real device matrix + thermal behaviour (user hardware)" },
  { id: "F11", title: "Web accessibility", base: 7501, module: "write-f-runtime", hostProof: "screen-reader audit in real DOM (user verdict)" },
  { id: "F12", title: "Security and CSP", base: 7551, module: "write-f-runtime", hostProof: "CSP enforced in served pages + capability suite in browser" },
  { id: "F13", title: "Three.js migration", base: 7601, module: "write-f-interact", hostProof: "converter fixtures + comparison renders" },
  { id: "F14", title: "Framework adapters", base: 7651, module: "write-f-interact", hostProof: "React/Vue/Svelte test apps + teardown checks" },
  { id: "F15", title: "Real-time interaction", base: 7701, module: "write-f-interact", hostProof: "interaction acceptance scene at interactive rates" },
  { id: "F16", title: "XR and WebXR", base: 7751, module: "write-f-interact", hostProof: "WebXR prototype on real hardware (no device claim here)" },
  { id: "F17", title: "Web audio/video", base: 7801, module: "write-f-media", hostProof: "codec matrix + camera capture + sync proof in browser" },
  { id: "F18", title: "Live streaming", base: 7851, module: "write-f-media", hostProof: "streaming transport prototype + latency report" },
  { id: "F19", title: "Web testing and matrix", base: 7901, module: "write-f-media", hostProof: "browser/device matrix execution + fuzz runs" },
  { id: "F20", title: "Web deployment and observability", base: 7951, module: "write-f-media", hostProof: "deployment runbook + dashboard + real SW registration" },
];

export function cellId(wsId: string, dim: string): number | null {
  const entry = WORKSTREAMS.find((w) => w.id === wsId);
  if (!entry || !dim.startsWith("D")) return null;
  const number = Number(dim.slice(1));
  if (!Number.isInteger(number) || number < 1 || number > 50) return null;
  return entry.base + number - 1;
}

export function remainingCells(): Array<{ cell: number; ws: string; dim: string }> {
  const out: Array<{ cell: number; ws: string; dim: string }> = [];
  for (const entry of WORKSTREAMS) {
    for (const dim of REMAINING_DIMS) {
      const cell = cellId(entry.id, dim);
      if (cell !== null) out.push({ cell, ws: entry.id, dim });
    }
  }
  return out.sort((a, b) => a.cell - b.cell);
}

export function auditCatalog(): string[] {
  const issues: string[] = [];
  if (COUNTED_DIMS.length + REMAINING_DIMS.length !== 50) {
    issues.push(`dimension accounting ${COUNTED_DIMS.length}+${REMAINING_DIMS.length} != 50`);
  }
  for (const dim of REMAINING_DIMS) {
    if (COUNTED_DIMS.includes(dim)) issues.push(`${dim} both counted and remaining`);
  }
  if (WORKSTREAMS.length !== 20) issues.push(`workstreams ${WORKSTREAMS.length} != 20`);
  WORKSTREAMS.forEach((entry, i) => {
    if (entry.base !== 7001 + i * 50) issues.push(`${entry.id} base ${entry.base} unexpected`);
  });
  const cells = remainingCells();
  if (cells.length !== 20 * REMAINING_DIMS.length) issues.push("remaining cell count unexpected");
  if (cells.some(({ cell }) => cell < 7001 || cell > 8000)) issues.push("cell outside RM-7001..8000");
  return issues;
}

export function redactRecord(
  record: Record<string, string>,
  allowlist: string[],
): { kept: Record<string, string>; dropped: string[] } {
  const kept: Record<string, string> = {};
  const dropped: string[] = [];
  for (const [key, value] of Object.entries(record)) {
    if (allowlist.includes(key)) kept[key] = value;
    else dropped.push(key);
  }
  return { kept, dropped };
}
