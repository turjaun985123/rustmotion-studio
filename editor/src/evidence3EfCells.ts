// Phase G writer 3: D06/D17/D30 cell-grade wiring evidence
// for domains E+F (RM-6001..8000). Phase F mounted one joint
// `resolveSurface` plan per workstream in the App Packs tab
// and the ledger counted 40 mounted instances, deliberately
// NOT 120 dimension cells. This slice separates the proof
// per dimension so the integrator can adjudicate cell by
// cell: D06 gets its own mount evidence, D17 its own
// accessibility/localization evidence, D30 its own web-tier
// matrix evidence -- 120 records, each with distinct proof
// fields and a stable hash. Pure logic over the Phase F
// catalog + surface resolver; no DOM, no clock, no IO.
//
// Double-count guard: if these 120 cells are promoted, the
// 40 joint instances counted in Phase F must be retired /
// replaced, so the net ledger gain is +80, never +120 on
// top of the instances. Screen-reader, real-display, mobile
// and XR-device verdicts remain the user's; F02 WebGPU
// pixels and F16 XR hardware stay unclaimed.

import {
  WORKSTREAM_ROWS,
  cellFor,
  rowFor,
  type WorkstreamRow,
} from "./evidence2EfCatalog";
import {
  auditSurfacePlans,
  resolveSurface,
  type Host,
  type SurfaceEnv,
  type SurfacePlan,
  type WebTier,
} from "./evidence2EfSurface";

export const CELL_GRADE_DIMENSIONS = ["D06", "D17", "D30"] as const;
export type CellGradeDimension = (typeof CELL_GRADE_DIMENSIONS)[number];

/** ARIA roles the E+F surfaces are allowed to ship. */
export const ALLOWED_ROLES = [
  "region",
  "tree",
  "form",
  "grid",
  "log",
  "listbox",
  "list",
  "dialog",
  "table",
  "status",
  "progressbar",
] as const;

export const MATRIX_HOSTS: readonly Host[] = ["tauri", "browser", "embed"];
export const MATRIX_TIERS: readonly WebTier[] = [
  "webgpu",
  "webgl2",
  "canvas2d",
  "none",
];

/** D30 environment matrix: 3 hosts x 4 tiers x session x XR
 * = 48 environments per workstream, language fixed to EN
 * (language/dir variation is D17 evidence, kept separate). */
export function matrixEnvs(): SurfaceEnv[] {
  const envs: SurfaceEnv[] = [];
  for (const host of MATRIX_HOSTS)
    for (const tier of MATRIX_TIERS)
      for (const session of [false, true])
        for (const xrSupported of [false, true])
          envs.push({ host, tier, session, xrSupported, lang: "en" });
  return envs;
}

export interface TierMatrix {
  ws: string;
  total: number;
  panel: number;
  readonly: number;
  blocked: number;
  /** Sorted unique EF2_* codes seen across the matrix. */
  codes: string[];
  /** Mounts in the 16 Tauri environments (native surface). */
  tauriPanel: number;
  plans: SurfacePlan[];
}

export function tierMatrix(ws: string): TierMatrix {
  const plans = matrixEnvs().map((env) => resolveSurface(ws, env));
  const count = (mount: SurfacePlan["mount"]) =>
    plans.filter((p) => p.mount === mount).length;
  const codes = [
    ...new Set(plans.map((p) => p.code).filter((c) => c !== null)),
  ].sort();
  return {
    ws,
    total: plans.length,
    panel: count("panel"),
    readonly: count("readonly"),
    blocked: count("blocked"),
    codes,
    tauriPanel: plans.slice(0, 16).filter((p) => p.mount === "panel").length,
    plans,
  };
}

/** FNV-1a hash, same family as the Phase F descriptor hash. */
export function evidenceHash(parts: readonly string[]): string {
  const s = parts.join("|");
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h.toString(16).padStart(8, "0");
}

export interface CellEvidence {
  ws: string;
  dim: CellGradeDimension;
  cell: number;
  /** Dimension-specific proof statements (not shared text). */
  proof: string[];
  hash: string;
}

function record(
  row: WorkstreamRow,
  dim: CellGradeDimension,
  proof: string[],
): CellEvidence {
  const cell = cellFor(row.id, dim) as number;
  return {
    ws: row.id,
    dim,
    cell,
    proof,
    hash: evidenceHash([row.id, dim, String(cell), ...proof]),
  };
}

/** D06 editor surface: which component mounts, whether it
 * mutates, and the mount decision across the env matrix. */
export function d06Evidence(row: WorkstreamRow): CellEvidence {
  const m = tierMatrix(row.id);
  return record(row, "D06", [
    `panel=${row.panel}`,
    `subject=${row.subject}`,
    `editable=${row.editable}`,
    `matrix panel=${m.panel} readonly=${m.readonly} blocked=${m.blocked} of ${m.total}`,
    `tauri panel=${m.tauriPanel}/16`,
    `refs=${row.refs.join(",")}`,
  ]);
}

/** D17 accessibility/localization: role, EN/BN labels, dir
 * rules, keyboard contract, focus order, reduced motion. */
export function d17Evidence(row: WorkstreamRow): CellEvidence {
  const en = resolveSurface(row.id, { host: "tauri", lang: "en" });
  const bn = resolveSurface(row.id, { host: "tauri", lang: "bn" });
  const ar = resolveSurface(row.id, { host: "tauri", lang: "ar-EG" });
  const still = resolveSurface(row.id, {
    host: "tauri",
    lang: "en",
    reducedMotion: true,
  });
  return record(row, "D17", [
    `role=${row.role}`,
    `labelEn=${en.aria.label}`,
    `labelBn=${bn.aria.label}`,
    `dir en=${en.aria.dir} bn=${bn.aria.dir} ar=${ar.aria.dir} rtlMirrored=${ar.rtlMirrored}`,
    `keyboard=${row.keyboard}`,
    `focusOrder=${en.focusOrder.join(">")}`,
    `motionMs default=${en.motionMs} reduced=${still.motionMs}`,
  ]);
}

/** D30 web runtime surface: tier/host/session/XR decision
 * matrix, typed codes, and the named fallback. */
export function d30Evidence(row: WorkstreamRow): CellEvidence {
  const m = tierMatrix(row.id);
  const browser = resolveSurface(row.id, { host: "browser", lang: "en" });
  const embed = resolveSurface(row.id, {
    host: "embed",
    lang: "en",
    session: true,
  });
  return record(row, "D30", [
    `fallback=${row.webFallback}`,
    `matrix panel=${m.panel} readonly=${m.readonly} blocked=${m.blocked} of ${m.total}`,
    `codes=${m.codes.join(",") || "none"}`,
    `browserNoSession=${browser.mount}/${browser.code ?? "panel"}`,
    `embedWithSession=${embed.mount}/${embed.code ?? "panel"}`,
    `domain=${row.domain}`,
  ]);
}

export function cellEvidenceFor(
  ws: string,
  dim: CellGradeDimension,
): CellEvidence | null {
  const row = rowFor(ws);
  if (!row) return null;
  if (dim === "D06") return d06Evidence(row);
  if (dim === "D17") return d17Evidence(row);
  return d30Evidence(row);
}

/** All 120 cell-grade records, catalog order, D06/D17/D30
 * per workstream. */
export function allCellEvidence(): CellEvidence[] {
  const out: CellEvidence[] = [];
  for (const row of WORKSTREAM_ROWS)
    for (const dim of CELL_GRADE_DIMENSIONS)
      out.push(cellEvidenceFor(row.id, dim) as CellEvidence);
  return out;
}

const BENGALI = /[\u0980-\u09ff]/;

/** Audit the 120 records: uniqueness, per-dimension counts,
 * proof separation, and the concrete D06/D17/D30 invariants
 * each cell claims. Sorted, deterministic issues. */
export function auditCellEvidence(
  records: readonly CellEvidence[] = allCellEvidence(),
): string[] {
  const issues: string[] = [];
  if (records.length !== 120)
    issues.push(`expected 120 cell records, got ${records.length}`);
  const cells = new Set(records.map((r) => r.cell));
  if (cells.size !== records.length) issues.push("duplicate cell numbers");
  for (const dim of CELL_GRADE_DIMENSIONS) {
    const n = records.filter((r) => r.dim === dim).length;
    if (n !== 40) issues.push(`${dim} expected 40 records, got ${n}`);
  }
  for (const r of records) {
    const row = rowFor(r.ws);
    if (!row) {
      issues.push(`${r.ws} ${r.dim} unknown workstream`);
      continue;
    }
    if (r.cell !== cellFor(r.ws, r.dim))
      issues.push(`${r.ws} ${r.dim} cell ${r.cell} != catalog math`);
    if (r.proof.length < 4) issues.push(`${r.ws} ${r.dim} thin proof`);
    if (
      r.hash !==
      evidenceHash([r.ws, r.dim, String(r.cell), ...r.proof])
    )
      issues.push(`${r.ws} ${r.dim} hash mismatch`);
    if (r.dim === "D06") {
      if (!/^editor\/src\/.+\.tsx$/.test(row.panel))
        issues.push(`${r.ws} D06 panel is not an editor component`);
      const m = tierMatrix(r.ws);
      if (m.panel + m.readonly + m.blocked !== 48)
        issues.push(`${r.ws} D06 matrix does not sum to 48`);
      if (m.tauriPanel !== 16)
        issues.push(`${r.ws} D06 Tauri must mount as panel in all 16 envs`);
    }
    if (r.dim === "D17") {
      if (!(ALLOWED_ROLES as readonly string[]).includes(row.role))
        issues.push(`${r.ws} D17 role ${row.role} not in allowlist`);
      if (!BENGALI.test(row.labelBn))
        issues.push(`${r.ws} D17 BN label has no Bengali script`);
      if (row.labelBn === row.title)
        issues.push(`${r.ws} D17 BN label equals EN title`);
      if (!row.keyboard.trim())
        issues.push(`${r.ws} D17 missing keyboard contract`);
    }
    if (r.dim === "D30") {
      if (!row.webFallback.trim())
        issues.push(`${r.ws} D30 missing web fallback`);
      const m = tierMatrix(r.ws);
      const planIssues = auditSurfacePlans(m.plans);
      if (planIssues.length > 0)
        issues.push(`${r.ws} D30 matrix plans: ${planIssues.join("; ")}`);
      for (const p of m.plans)
        if (p.mount !== "panel" && (!p.code || !p.fallback.trim()))
          issues.push(`${r.ws} D30 ${p.mount} plan without code/fallback`);
    }
  }
  // Proof separation: the three dimensions of one workstream
  // must not be the same text re-labelled.
  for (const row of WORKSTREAM_ROWS) {
    const proofs = CELL_GRADE_DIMENSIONS.map((dim) =>
      records
        .find((r) => r.ws === row.id && r.dim === dim)
        ?.proof.join("|"),
    );
    if (new Set(proofs).size !== 3)
      issues.push(`${row.id} D06/D17/D30 proof not separated`);
  }
  return issues.sort();
}

/** Ledger math for promotion. Phase F counted 40 joint
 * mounted instances; promoting 120 cells replaces them. */
export function promotionMath() {
  return {
    priorJointInstances: 40,
    cellGradeCells: 120,
    netNewIfPromoted: 80,
    doubleCountGuard:
      "retire the 40 Phase F joint instances when promoting " +
      "the 120 D06/D17/D30 cells; net gain is +80, not +120",
  };
}
