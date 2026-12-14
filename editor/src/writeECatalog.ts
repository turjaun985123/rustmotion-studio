// Write-all domain E (Editor/HCI, RM-6001..7000): catalog for
// every cell not counted on main after Phase G. Counted before
// this slice (docs/mega/g-ef-evidence.md): D01/D03/D06/D09/D10/
// D11/D13/D15/D16/D17/D20/D21/D24/D26/D30/D34/D36/D44 in full,
// D02 partial (catalog-only schema names excluded). Remaining:
// 31 dimensions x E01..E20 = 620 cells, plus D02 for all 20
// workstreams as real versioned schema symbols below (640
// cells addressed). Code-exists, unverified: no local build or
// test was run; CI is the judge after integration. Nothing
// here counts, closes, or promotes any cell by itself.

export type ScriptAccess = "write" | "read" | "none";

export interface EditorProfile {
  id: string; // E01..E20
  title: string;
  slug: string; // command/CLI slug, kebab-case
  entity: string; // primary edited entity
  schemaName: string; // D02 versioned model name
  schemaVersion: number;
  fields: readonly string[]; // D02 required fields
  command: string; // D04 session command (apply form)
  inspectCommand: string; // D04 read form
  scriptFn: string; // D05 RMScript binding ("" when none)
  scriptAccess: ScriptAccess;
  formats: readonly string[]; // D08 import/export formats
  dccFormat: string; // D42 interchange format
  preset: string; // D28 shipped preset name
  capability: string; // D14 capability required to mutate
  destructive: boolean; // D38 approval-gated mutation exists
  budgetMs: number; // D12 frame/interaction budget model
  ownerRole: string; // D50 role (named person is human's call)
  runbook: string; // D50 support path
  tutorial: string; // D27/D48 scenario name
}

export const EDITOR_PROFILES: readonly EditorProfile[] = [
  { id: "E01", title: "Viewport", slug: "viewport", entity: "camera", schemaName: "ViewportState", schemaVersion: 1, fields: ["camera", "selection", "gizmoMode"], command: "viewport_apply", inspectCommand: "viewport_inspect", scriptFn: "editor.viewport", scriptAccess: "write", formats: ["json", "png"], dccFormat: "gltf", preset: "orbit-default", capability: "editor.viewport.write", destructive: false, budgetMs: 16, ownerRole: "editor-viewport owner", runbook: "docs/VIEWPORT.md", tutorial: "orbit-frame-select" },
  { id: "E02", title: "Scene outliner", slug: "outliner", entity: "scene-node", schemaName: "OutlinerNode", schemaVersion: 1, fields: ["uid", "parent", "kind", "visible", "locked"], command: "outliner_apply", inspectCommand: "outliner_inspect", scriptFn: "editor.outliner", scriptAccess: "write", formats: ["json", "csv"], dccFormat: "usd", preset: "group-by-kind", capability: "editor.outliner.write", destructive: true, budgetMs: 16, ownerRole: "editor-outliner owner", runbook: "docs/EDITOR.md", tutorial: "filter-reparent-rename" },
  { id: "E03", title: "Inspector", slug: "inspector", entity: "field-schema", schemaName: "FieldSchema", schemaVersion: 1, fields: ["path", "kind", "range", "group"], command: "inspector_apply", inspectCommand: "inspector_inspect", scriptFn: "editor.inspector", scriptAccess: "write", formats: ["json"], dccFormat: "json-schema", preset: "transform-basic", capability: "editor.inspector.write", destructive: false, budgetMs: 8, ownerRole: "editor-inspector owner", runbook: "docs/EDITOR.md", tutorial: "edit-mixed-selection" },
  { id: "E04", title: "Timeline", slug: "timeline", entity: "clip", schemaName: "TimelineView", schemaVersion: 1, fields: ["window", "clips", "markers", "loop"], command: "timeline_apply", inspectCommand: "timeline_inspect", scriptFn: "editor.timeline", scriptAccess: "write", formats: ["json", "edl", "otio"], dccFormat: "otio", preset: "shot-lane", capability: "editor.timeline.write", destructive: true, budgetMs: 16, ownerRole: "editor-timeline owner", runbook: "docs/ANIMATION.md", tutorial: "trim-ripple-loop" },
  { id: "E05", title: "Curve editor", slug: "curve", entity: "curve-channel", schemaName: "CurveChannel", schemaVersion: 1, fields: ["keys", "tangents", "interpolation"], command: "curve_apply", inspectCommand: "curve_inspect", scriptFn: "editor.curve", scriptAccess: "write", formats: ["json", "csv"], dccFormat: "fcurve-json", preset: "ease-in-out", capability: "editor.curve.write", destructive: false, budgetMs: 16, ownerRole: "editor-curve owner", runbook: "docs/ANIMATION.md", tutorial: "key-tangent-bake" },
  { id: "E06", title: "Material graph", slug: "material-graph", entity: "material-node", schemaName: "MaterialGraph", schemaVersion: 1, fields: ["nodes", "ports", "edges"], command: "material_graph_apply", inspectCommand: "material_graph_inspect", scriptFn: "editor.materialGraph", scriptAccess: "write", formats: ["json", "mtlx"], dccFormat: "materialx", preset: "pbr-basic", capability: "editor.material.write", destructive: false, budgetMs: 33, ownerRole: "editor-material owner", runbook: "docs/ARCHITECTURE.md", tutorial: "wire-pbr-preview" },
  { id: "E07", title: "Rig editor", slug: "rig", entity: "bone", schemaName: "RigModel", schemaVersion: 1, fields: ["bones", "parents", "weights", "constraints"], command: "rig_apply", inspectCommand: "rig_inspect", scriptFn: "editor.rig", scriptAccess: "write", formats: ["json", "gltf"], dccFormat: "gltf", preset: "biped-basic", capability: "editor.rig.write", destructive: true, budgetMs: 33, ownerRole: "editor-rig owner", runbook: "docs/RIGGING.md", tutorial: "bone-weights-ik" },
  { id: "E08", title: "Asset browser", slug: "assets", entity: "asset-item", schemaName: "AssetItem", schemaVersion: 1, fields: ["id", "kind", "hash", "tags", "missing"], command: "assets_apply", inspectCommand: "assets_inspect", scriptFn: "editor.assets", scriptAccess: "write", formats: ["json", "csv"], dccFormat: "gltf", preset: "production-assets", capability: "editor.assets.write", destructive: true, budgetMs: 50, ownerRole: "editor-assets owner", runbook: "docs/ASSETS.md", tutorial: "search-relink-import" },
  { id: "E09", title: "Script IDE", slug: "script-ide", entity: "diagnostic", schemaName: "Diagnostic", schemaVersion: 1, fields: ["span", "severity", "code", "message"], command: "script_ide_apply", inspectCommand: "script_ide_inspect", scriptFn: "editor.scriptIde", scriptAccess: "read", formats: ["rmscript", "json"], dccFormat: "lsp-json", preset: "rmscript-starter", capability: "editor.script.write", destructive: false, budgetMs: 50, ownerRole: "editor-script owner", runbook: "docs/RMSCRIPT.md", tutorial: "diagnostic-fix-run" },
  { id: "E10", title: "Console and debugger", slug: "console", entity: "log-entry", schemaName: "LogBuffer", schemaVersion: 1, fields: ["entries", "cap", "level"], command: "console_apply", inspectCommand: "console_inspect", scriptFn: "", scriptAccess: "none", formats: ["json", "log"], dccFormat: "dap-json", preset: "errors-only", capability: "editor.console.debug", destructive: false, budgetMs: 8, ownerRole: "editor-console owner", runbook: "docs/EDITOR.md", tutorial: "breakpoint-inspect-step" },
  { id: "E11", title: "Command palette", slug: "palette", entity: "command", schemaName: "CommandRegistry", schemaVersion: 1, fields: ["id", "title", "context", "shortcut"], command: "palette_apply", inspectCommand: "palette_inspect", scriptFn: "editor.palette", scriptAccess: "read", formats: ["json"], dccFormat: "json", preset: "favorites-first", capability: "editor.palette.write", destructive: false, budgetMs: 8, ownerRole: "editor-palette owner", runbook: "docs/EDITOR.md", tutorial: "fuzzy-run-rebind" },
  { id: "E12", title: "Undo and history", slug: "history", entity: "history-entry", schemaName: "History", schemaVersion: 1, fields: ["entries", "cursor", "checkpoints", "cap"], command: "history_apply", inspectCommand: "history_inspect", scriptFn: "editor.history", scriptAccess: "write", formats: ["json"], dccFormat: "json", preset: "checkpoint-on-save", capability: "editor.history.write", destructive: true, budgetMs: 8, ownerRole: "editor-history owner", runbook: "docs/EDITOR.md", tutorial: "undo-jump-checkpoint" },
  { id: "E13", title: "Autosave and recovery", slug: "recovery", entity: "recovery-candidate", schemaName: "RecoveryCandidate", schemaVersion: 1, fields: ["path", "hash", "dirty", "savedAt"], command: "recovery_apply", inspectCommand: "recovery_inspect", scriptFn: "", scriptAccess: "none", formats: ["json", "rmsproj"], dccFormat: "json", preset: "autosave-60s", capability: "editor.recovery.write", destructive: true, budgetMs: 100, ownerRole: "editor-recovery owner", runbook: "docs/PROJECT_FORMAT.md", tutorial: "crash-recover-restore" },
  { id: "E14", title: "Workspace and layout", slug: "layout", entity: "dock-node", schemaName: "DockTree", schemaVersion: 1, fields: ["tabs", "splits", "sizes", "active"], command: "layout_apply", inspectCommand: "layout_inspect", scriptFn: "editor.layout", scriptAccess: "write", formats: ["json"], dccFormat: "json", preset: "animation-role", capability: "editor.layout.write", destructive: false, budgetMs: 16, ownerRole: "editor-layout owner", runbook: "docs/EDITOR.md", tutorial: "dock-save-role-preset" },
  { id: "E15", title: "Accessibility", slug: "accessibility", entity: "a11y-finding", schemaName: "A11yAudit", schemaVersion: 1, fields: ["contrastPairs", "focusOrder", "labels"], command: "accessibility_apply", inspectCommand: "accessibility_inspect", scriptFn: "editor.accessibility", scriptAccess: "read", formats: ["json", "html"], dccFormat: "wcag-json", preset: "wcag-aa", capability: "editor.a11y.write", destructive: false, budgetMs: 50, ownerRole: "editor-accessibility owner", runbook: "docs/EDITOR.md", tutorial: "keyboard-contrast-audit" },
  { id: "E16", title: "Localization", slug: "localization", entity: "dictionary-entry", schemaName: "Dictionary", schemaVersion: 1, fields: ["key", "en", "bn", "plurals"], command: "localization_apply", inspectCommand: "localization_inspect", scriptFn: "editor.localization", scriptAccess: "read", formats: ["json", "po", "xliff"], dccFormat: "xliff", preset: "en-bn", capability: "editor.i18n.write", destructive: false, budgetMs: 16, ownerRole: "editor-localization owner", runbook: "docs/SUBTITLES.md", tutorial: "bangla-rtl-switch" },
  { id: "E17", title: "Collaboration and review", slug: "review", entity: "review-thread", schemaName: "ReviewThread", schemaVersion: 1, fields: ["anchor", "comments", "resolved"], command: "review_apply", inspectCommand: "review_inspect", scriptFn: "editor.review", scriptAccess: "write", formats: ["json", "csv"], dccFormat: "json", preset: "director-review", capability: "editor.review.write", destructive: false, budgetMs: 50, ownerRole: "editor-review owner", runbook: "docs/EDITOR.md", tutorial: "comment-approve-resolve" },
  { id: "E18", title: "Performance and UX", slug: "perf", entity: "frame-stat", schemaName: "FrameStats", schemaVersion: 1, fields: ["mean", "p50", "p95", "max", "overBudget"], command: "perf_apply", inspectCommand: "perf_inspect", scriptFn: "editor.perf", scriptAccess: "read", formats: ["json", "csv"], dccFormat: "json", preset: "60fps-budget", capability: "editor.perf.write", destructive: false, budgetMs: 16, ownerRole: "editor-perf owner", runbook: "docs/VIEWPORT.md", tutorial: "frame-budget-tier" },
  { id: "E19", title: "Plugin UI", slug: "plugin-ui", entity: "plugin-panel", schemaName: "PluginPanelRegistration", schemaVersion: 1, fields: ["id", "apiVersion", "capabilities"], command: "plugin_ui_apply", inspectCommand: "plugin_ui_inspect", scriptFn: "editor.pluginUi", scriptAccess: "write", formats: ["json"], dccFormat: "json", preset: "declarative-panel", capability: "editor.plugin.write", destructive: true, budgetMs: 50, ownerRole: "editor-plugin owner", runbook: "docs/PLUGINS.md", tutorial: "register-panel-sandbox" },
  { id: "E20", title: "Editor testing and telemetry", slug: "testing", entity: "telemetry-event", schemaName: "TelemetryEvent", schemaVersion: 1, fields: ["name", "bucketedDuration", "optIn"], command: "testing_apply", inspectCommand: "testing_inspect", scriptFn: "", scriptAccess: "none", formats: ["json", "junit"], dccFormat: "junit-xml", preset: "smoke-suite", capability: "editor.testing.write", destructive: false, budgetMs: 100, ownerRole: "editor-testing owner", runbook: "docs/GITHUB_ACTIONS.md", tutorial: "tour-telemetry-optin" },
];

export interface RemainingDimension {
  id: string;
  name: string;
  module: string; // writeE*.ts carrying the logic
  proof: string; // what the code itself proves
  stillOwed: string; // honest remainder, never hidden
}

/** 31 uncounted dims + D02 (partial) = 32 addressed here. */
export const WRITE_E_DIMENSIONS: readonly RemainingDimension[] = [
  { id: "D02", name: "Domain model and schema", module: "writeECatalog", proof: "versioned schema descriptor + field validator per WS", stillOwed: "integrator/CI promotion; schema generation per model type" },
  { id: "D04", name: "Command and session API", module: "writeECommands", proof: "typed inspect/apply spec, arg validation, inverse (undo) plan", stillOwed: "audit against live session registry + wiring" },
  { id: "D05", name: "RMScript API", module: "writeECommands", proof: "binding spec + call/capability validation; none where correct", stillOwed: "runtime binding execution in RMScript host" },
  { id: "D07", name: "Agent and MCP tool", module: "writeECommands", proof: "tool schema, preconditions, approval gate evaluation", stillOwed: "MCP transport registration + live agent run" },
  { id: "D08", name: "Import and export", module: "writeEExchange", proof: "round-trip model with explicit loss report per format", stillOwed: "real file fixtures through importers/exporters" },
  { id: "D12", name: "Performance budget", module: "writeEProof", proof: "budget judge over injected samples, measured/model labelled", stillOwed: "measured numbers on user hardware/browsers" },
  { id: "D14", name: "Security and capability", module: "writeEGovern", proof: "capability grant check, deny-by-default, scope prefixes", stillOwed: "enforcement in served/host surface" },
  { id: "D18", name: "Undo and recovery", module: "writeERecovery", proof: "journal replay to any cursor, inverse application", stillOwed: "crash-safe restoration exercised end to end" },
  { id: "D19", name: "Collaboration and diff", module: "writeERecovery", proof: "semantic diff + three-way merge with conflict report", stillOwed: "concurrent-edit transport" },
  { id: "D22", name: "Integration tests", module: "writeEProof", proof: "scenario spec + result evaluation over real-path steps", stillOwed: "real session/renderer/browser execution in CI" },
  { id: "D23", name: "Golden fixtures", module: "writeEProof", proof: "deterministic golden manifest + hash comparison", stillOwed: "produced goldens; image look verdict is human" },
  { id: "D25", name: "CI gate", module: "writeEProof", proof: "gate spec + verdict evaluation (typecheck/vitest jobs)", stillOwed: "CI green on merged commit" },
  { id: "D27", name: "Tutorial and example", module: "writeERecovery", proof: "executable step runner with precondition checks", stillOwed: "click-tested in shipped UI" },
  { id: "D28", name: "Template and preset", module: "writeEGovern", proof: "preset instantiation + validation per WS", stillOwed: "preset shipped/mounted in app" },
  { id: "D29", name: "CLI surface", module: "writeECommands", proof: "argv parse + machine-readable JSON result rendering", stillOwed: "CLI binary wiring" },
  { id: "D31", name: "Native runtime surface", module: "writeEProof", proof: "native/web decision with hardware assumptions stated", stillOwed: "real-display Tauri verdict (user)" },
  { id: "D32", name: "Distributed worker surface", module: "writeEExchange", proof: "chunk/lease/retry plan with fencing generations", stillOwed: "worker-host execution" },
  { id: "D33", name: "Cache and streaming", module: "writeEExchange", proof: "invalidation + bounded streaming window plan", stillOwed: "real cache/CDN behaviour" },
  { id: "D35", name: "Quality tiers", module: "writeEProof", proof: "preview/review/final tier selection with named losses", stillOwed: "tier pixels judged (user)" },
  { id: "D37", name: "Cost controls", module: "writeEGovern", proof: "estimate vs budget/cap with approval threshold", stillOwed: "enforcement on real spend" },
  { id: "D38", name: "Approval gates", module: "writeEGovern", proof: "destructive/expensive/external gate evaluation", stillOwed: "gate exercised end to end in UI" },
  { id: "D39", name: "Backup and recovery", module: "writeERecovery", proof: "snapshot manifest + restore verification/corruption path", stillOwed: "restore drill on real project files" },
  { id: "D40", name: "Concurrency", module: "writeERecovery", proof: "version-vector ordering + stale-write rejection", stillOwed: "concurrent execution proof" },
  { id: "D41", name: "Plugin and extension boundary", module: "writeEGovern", proof: "capability-scoped hook registration + compat check", stillOwed: "example plugin hosted in sandbox" },
  { id: "D42", name: "Interoperability and DCC", module: "writeEExchange", proof: "DCC mapping table with per-field loss classification", stillOwed: "converter fixtures + comparison renders" },
  { id: "D43", name: "Asset pipeline", module: "writeEExchange", proof: "identity/hash/relink/license pipeline plan + validation", stillOwed: "pipeline execution on production assets" },
  { id: "D45", name: "API compatibility", module: "writeEGovern", proof: "contract diff: breaking vs additive classification", stillOwed: "compat suite against released contracts" },
  { id: "D46", name: "Deprecation", module: "writeEGovern", proof: "deprecation window/removal policy evaluation", stillOwed: "a real deprecated surface through its window" },
  { id: "D47", name: "Release gate", module: "writeEGovern", proof: "release checklist evaluation incl. rollback evidence", stillOwed: "release cut from this code" },
  { id: "D48", name: "Acceptance demo", module: "writeERecovery", proof: "acceptance scenario spec + pass/fail evaluation", stillOwed: "demo executed/click-tested" },
  { id: "D49", name: "Proof artifact", module: "writeEProof", proof: "hash-chained proof manifest + verification", stillOwed: "signed evidence bundle" },
  { id: "D50", name: "Ownership and runbook", module: "writeEGovern", proof: "owner role + runbook + escalation path per WS", stillOwed: "named person (human decision) + drilled runbook" },
];

/** Dimensions counted in full before this slice (Phase G). */
export const PRIOR_COUNTED_E = [
  "D01", "D03", "D06", "D09", "D10", "D11", "D13", "D15", "D16",
  "D17", "D20", "D21", "D24", "D26", "D30", "D34", "D36", "D44",
] as const;

export function profileFor(id: string): EditorProfile | undefined {
  return EDITOR_PROFILES.find((p) => p.id === id);
}

export function requireProfile(id: string): EditorProfile {
  const p = profileFor(id);
  if (!p) throw new Error(`unknown editor workstream: ${id}`);
  return p;
}

/** RM cell: E01 base 6001, each WS spans 50, dim Dnn offset nn-1. */
export function cellForE(ws: string, dim: string): number | null {
  const m = /^E(0[1-9]|1[0-9]|20)$/.exec(ws);
  const d = /^D([0-9]{2})$/.exec(dim);
  if (!m || !d) return null;
  const dimN = Number(d[1]);
  if (dimN < 1 || dimN > 50) return null;
  return 6001 + (Number(m[1]) - 1) * 50 + (dimN - 1);
}

export function writeECells(): { ws: string; dim: string; cell: number }[] {
  const out: { ws: string; dim: string; cell: number }[] = [];
  for (const p of EDITOR_PROFILES)
    for (const d of WRITE_E_DIMENSIONS) {
      const cell = cellForE(p.id, d.id);
      if (cell !== null) out.push({ ws: p.id, dim: d.id, cell });
    }
  return out;
}

/** FNV-1a 32-bit, hex. Deterministic; no clock/random/IO. */
export function hashE(text: string): string {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h.toString(16).padStart(8, "0");
}

export function stableJson(value: unknown): string {
  if (value === null || typeof value !== "object")
    return JSON.stringify(value) ?? "null";
  if (Array.isArray(value)) return `[${value.map(stableJson).join(",")}]`;
  const rec = value as Record<string, unknown>;
  return `{${Object.keys(rec).sort().map((k) => `${JSON.stringify(k)}:${stableJson(rec[k])}`).join(",")}}`;
}

// ---- D02: versioned schema descriptor + validation ----

export interface SchemaDescriptor {
  ws: string;
  name: string;
  version: number;
  fields: readonly string[];
  invariants: readonly string[];
}

export function schemaFor(ws: string): SchemaDescriptor {
  const p = requireProfile(ws);
  return {
    ws: p.id,
    name: p.schemaName,
    version: p.schemaVersion,
    fields: p.fields,
    invariants: [
      `${p.entity} identity is stable across edits`,
      `mutations validate against ${p.schemaName} v${p.schemaVersion} before dispatch`,
      `unknown fields are rejected, never silently dropped`,
    ],
  };
}

/** Validate a candidate record against the WS schema. */
export function validateSchemaRecord(
  ws: string,
  record: Record<string, unknown>,
): string[] {
  const s = schemaFor(ws);
  const issues: string[] = [];
  for (const f of s.fields)
    if (!(f in record)) issues.push(`${s.name}: missing field ${f}`);
  for (const k of Object.keys(record))
    if (!s.fields.includes(k) && k !== "schemaVersion")
      issues.push(`${s.name}: unknown field ${k}`);
  if ("schemaVersion" in record && record.schemaVersion !== s.version)
    issues.push(`${s.name}: schemaVersion ${String(record.schemaVersion)} != ${s.version}`);
  return issues;
}

export function auditWriteECatalog(): string[] {
  const issues: string[] = [];
  if (EDITOR_PROFILES.length !== 20) issues.push("need 20 profiles");
  const ids = new Set<string>();
  const slugs = new Set<string>();
  for (const p of EDITOR_PROFILES) {
    if (ids.has(p.id)) issues.push(`dup ws ${p.id}`);
    ids.add(p.id);
    if (slugs.has(p.slug)) issues.push(`dup slug ${p.slug}`);
    slugs.add(p.slug);
    if (!/^[a-z][a-z0-9-]*$/.test(p.slug)) issues.push(`${p.id}: slug not kebab`);
    if (p.fields.length < 3) issues.push(`${p.id}: schema needs >=3 fields`);
    if (p.scriptAccess === "none" && p.scriptFn !== "")
      issues.push(`${p.id}: scriptAccess none but scriptFn set`);
    if (p.scriptAccess !== "none" && !p.scriptFn.startsWith("editor."))
      issues.push(`${p.id}: scriptFn must be editor.*`);
    if (p.formats.length === 0) issues.push(`${p.id}: no formats`);
    if (p.budgetMs <= 0) issues.push(`${p.id}: budgetMs must be positive`);
  }
  const dims = new Set(WRITE_E_DIMENSIONS.map((d) => d.id));
  if (dims.size !== WRITE_E_DIMENSIONS.length) issues.push("dup dimension");
  for (const d of PRIOR_COUNTED_E)
    if (dims.has(d)) issues.push(`${d} already counted; double-count risk`);
  const all = new Set<string>([...dims, ...PRIOR_COUNTED_E]);
  if (all.size !== 50) issues.push(`dimension accounting ${all.size} != 50`);
  const cells = writeECells();
  if (cells.length !== 640) issues.push(`cells ${cells.length} != 640`);
  if (new Set(cells.map((c) => c.cell)).size !== cells.length)
    issues.push("dup cell");
  for (const c of cells)
    if (c.cell < 6001 || c.cell > 7000) issues.push(`cell out of range ${c.cell}`);
  return issues;
}
