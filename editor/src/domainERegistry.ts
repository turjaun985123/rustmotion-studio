// Domain E fix-phase registry (Editor/HCI RM-6001..7000).
// Enforces the true partition in CI; invents no surface.
//
// w-e's PRIOR_COUNTED_E list (18 dims) is mislabelled: per
// PROGRAM_STATUS Phase E/F/G tables only 12 dims were counted
// in full before the fix phase. D13/D15/D20/D36/D44 were
// zeroed in Phase G and claimed by h-cdef (merged wired in
// Domain C, uncounted); D16 was zeroed in Phase G and is
// claimed by neither w-e nor h-cdef. D02 was counted 28/40
// across E+F in Phase E; the E share reconstructed from
// schema names that are real code symbols outside the
// evidence catalogs is 14 (catalog-only: E04 TimelineView,
// E05 CurveChannel, E07 RigModel, E11 CommandRegistry,
// E14 DockTree, E15 A11yAudit), matching 14 on the F side.
//
// Partition: prior-full 12x20=240 + h-cdef E 5x20=100 +
// D16 x20 + w-e written 32x20=640 = 1,000 distinct cells,
// with prior-counted D02 x14 inside the w-e 640.

import {
  PRIOR_COUNTED_E,
  WRITE_E_DIMENSIONS,
  cellForE,
  writeECells,
} from "./writeECatalog";
import { tierPlan } from "./writeEProof";

export const PRIOR_FULL_E = [
  "D01", "D03", "D06", "D09", "D10", "D11",
  "D17", "D21", "D24", "D26", "D30", "D34",
] as const;
export const H_CDEF_E = ["D13", "D15", "D20", "D36", "D44"] as const;
export const UNCLAIMED_E = ["D16"] as const;
/** D02 workstreams whose schema name was catalog-only in
 * Phase E (not counted then; w-e descriptor alone does not
 * make the name a real type). */
export const D02_CATALOG_ONLY_E = [
  "E04", "E05", "E07", "E11", "E14", "E15",
] as const;

export function auditDomainEPartition(): string[] {
  const issues: string[] = [];
  const written = WRITE_E_DIMENSIONS.map((d) => d.id);
  const all = [
    ...PRIOR_FULL_E, ...H_CDEF_E, ...UNCLAIMED_E, ...written,
  ];
  if (all.length !== 50) issues.push(`dims ${all.length} != 50`);
  if (new Set(all).size !== 50) issues.push("dimension overlap");
  // w-e's 18 = prior-full 12 + h-cdef 5 + D16, exactly.
  const wE = [...PRIOR_COUNTED_E].sort().join(",");
  const decomposed = [...PRIOR_FULL_E, ...H_CDEF_E, ...UNCLAIMED_E]
    .sort().join(",");
  if (wE !== decomposed)
    issues.push("w-e prior list != prior-full + h-cdef + D16");
  const cells = new Set<number>();
  for (const dim of all)
    for (let ws = 1; ws <= 20; ws++) {
      const cell = cellForE(`E${String(ws).padStart(2, "0")}`, dim);
      if (cell === null || cell < 6001 || cell > 7000)
        issues.push(`bad cell ${dim} ws${ws}`);
      else cells.add(cell);
    }
  if (cells.size !== 1000) issues.push(`cells ${cells.size} != 1000`);
  if (writeECells().length !== 640) issues.push("w-e cells != 640");
  return issues;
}

/** D35 audit fact: w-e tier scales/losses are one template
 * (identical scales; preview loss interpolates the title),
 * not distinct authored per-workstream plans. Returns the
 * number of distinct preview-loss shapes after removing the
 * title, so CI pins the finding the audit zeroes on. */
export function tierTemplateShapes(): number {
  const shapes = new Set<string>();
  for (let ws = 1; ws <= 20; ws++) {
    const id = `E${String(ws).padStart(2, "0")}`;
    const preview = tierPlan(id, "preview");
    shapes.add(
      `${preview.scale}|${preview.losses.join(";").replace(/^.* preview/, "TITLE preview")}`,
    );
  }
  return shapes.size;
}
