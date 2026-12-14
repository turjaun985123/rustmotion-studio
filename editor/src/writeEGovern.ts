// Write-all domain E: D14 capability, D28 template/preset,
// D37 cost, D38 approval, D41 plugin boundary, D45 API
// compatibility, D46 deprecation, D47 release gate, D50
// ownership/runbook, for E01..E20. Pure logic; code-exists,
// unverified. D50 owner is a role: naming a person and
// drilling the runbook remain the human's decision.

import { requireProfile } from "./writeECatalog";

// ---- D14: security and capability ----

export function checkCapability(
  ws: string, granted: readonly string[], mutating: boolean,
): { allowed: boolean; issues: string[] } {
  const p = requireProfile(ws);
  if (!mutating) return { allowed: true, issues: [] }; // inspect is read-only
  const ok = granted.some(
    (g) => g === p.capability || g === "editor.*.write" ||
      (g.endsWith(".*") && p.capability.startsWith(g.slice(0, -1))),
  );
  return ok
    ? { allowed: true, issues: [] }
    : { allowed: false, issues: [`deny-by-default: missing ${p.capability}`] };
}

// ---- D28: template and preset ----

export interface PresetInstance {
  ws: string; preset: string; entity: string;
  values: Record<string, unknown>;
}

export function instantiatePreset(ws: string): PresetInstance {
  const p = requireProfile(ws);
  const values: Record<string, unknown> = {};
  for (const f of p.fields) values[f] = null;
  return { ws: p.id, preset: p.preset, entity: p.entity, values };
}

export function validatePreset(ws: string, inst: PresetInstance): string[] {
  const p = requireProfile(ws);
  const issues: string[] = [];
  if (inst.preset !== p.preset) issues.push(`unknown preset ${inst.preset} for ${p.id}`);
  for (const f of p.fields)
    if (!(f in inst.values)) issues.push(`preset missing field ${f}`);
  return issues;
}

// ---- D37: cost controls ----

export interface CostVerdict {
  ws: string; estimate: number; budget: number; cap: number;
  verdict: "within-budget" | "needs-approval" | "over-cap";
}

export function costVerdict(ws: string, items: number, unitCost: number): CostVerdict {
  const p = requireProfile(ws);
  const estimate = Math.max(0, items) * Math.max(0, unitCost);
  const budget = p.budgetMs * 10;
  const cap = budget * 4;
  return {
    ws: p.id, estimate, budget, cap,
    verdict: estimate <= budget ? "within-budget" : estimate <= cap ? "needs-approval" : "over-cap",
  };
}

// ---- D38: approval gates ----

export function approvalGate(
  ws: string,
  action: { destructive: boolean; expensive: boolean; external: boolean; approved: boolean },
): { allowed: boolean; reasons: string[] } {
  requireProfile(ws);
  const reasons: string[] = [];
  if (action.destructive) reasons.push("destructive action");
  if (action.expensive) reasons.push("expensive action");
  if (action.external) reasons.push("external/publish action");
  if (reasons.length === 0) return { allowed: true, reasons: [] };
  return { allowed: action.approved, reasons };
}

// ---- D41: plugin and extension boundary ----

export interface HookRegistration {
  ws: string; hookId: string; apiVersion: number;
  capabilities: readonly string[];
}

export function validateHook(ws: string, hook: HookRegistration): string[] {
  const p = requireProfile(ws);
  const issues: string[] = [];
  if (!/^[a-z][a-z0-9-]*$/.test(hook.hookId)) issues.push("hookId must be kebab-case");
  if (hook.apiVersion !== 1) issues.push(`unsupported hook apiVersion ${hook.apiVersion}`);
  for (const c of hook.capabilities)
    if (c !== p.capability && !c.startsWith("editor.read"))
      issues.push(`capability ${c} outside ${p.id} boundary`);
  return issues;
}

// ---- D45: API compatibility ----

export interface ContractChange { kind: "added-field" | "removed-field" | "renamed-field" | "type-change" | "added-command"; name: string }

export function classifyCompat(changes: readonly ContractChange[]): {
  breaking: string[]; additive: string[]; majorBumpRequired: boolean;
} {
  const breaking: string[] = [];
  const additive: string[] = [];
  for (const c of changes) {
    if (c.kind === "added-field" || c.kind === "added-command") additive.push(c.name);
    else breaking.push(c.name);
  }
  return { breaking, additive, majorBumpRequired: breaking.length > 0 };
}

export function contractFor(ws: string): { ws: string; version: string; commands: string[]; fields: readonly string[] } {
  const p = requireProfile(ws);
  return { ws: p.id, version: `${p.schemaName}@${p.schemaVersion}`, commands: [p.inspectCommand, p.command], fields: p.fields };
}

// ---- D46: deprecation ----

export interface DeprecationVerdict {
  ws: string; surface: string; state: "active" | "deprecated" | "removable" | "removed";
  warning: string | null;
}

export function deprecationVerdict(
  ws: string, surface: string,
  timeline: { deprecatedIn: number; currentMajor: number; removedIn?: number },
): DeprecationVerdict {
  requireProfile(ws);
  if (timeline.removedIn !== undefined && timeline.currentMajor >= timeline.removedIn)
    return { ws, surface, state: "removed", warning: `${surface} was removed in v${timeline.removedIn}` };
  // Removal allowed only after one full major of deprecation.
  if (timeline.currentMajor > timeline.deprecatedIn)
    return { ws, surface, state: "removable", warning: `${surface} deprecated since v${timeline.deprecatedIn}; migration window elapsed` };
  if (timeline.currentMajor === timeline.deprecatedIn)
    return { ws, surface, state: "deprecated", warning: `${surface} is deprecated; removal no earlier than v${timeline.deprecatedIn + 1}` };
  return { ws, surface, state: "active", warning: null };
}

// ---- D47: release gate ----

export interface ReleaseEvidence {
  testsGreen: boolean; securityReviewed: boolean; docsUpdated: boolean;
  migrationChecked: boolean; rollbackReady: boolean;
}

export function releaseGate(ws: string, ev: ReleaseEvidence): { pass: boolean; missing: string[] } {
  requireProfile(ws);
  const missing: string[] = [];
  if (!ev.testsGreen) missing.push("tests/CI green");
  if (!ev.securityReviewed) missing.push("security review");
  if (!ev.docsUpdated) missing.push("docs updated");
  if (!ev.migrationChecked) missing.push("migration checked");
  if (!ev.rollbackReady) missing.push("rollback evidence");
  return { pass: missing.length === 0, missing };
}

// ---- D50: ownership and runbook ----

export interface Ownership {
  ws: string; ownerRole: string; ownerPerson: string | null;
  runbook: string; escalation: string; supportPath: string;
}

export function ownershipFor(ws: string): Ownership {
  const p = requireProfile(ws);
  return {
    ws: p.id, ownerRole: p.ownerRole, ownerPerson: null,
    runbook: p.runbook,
    escalation: `${p.ownerRole} -> editor lead -> human owner (named person owed)`,
    supportPath: `docs/mega/w-e-cells.md#${p.id.toLowerCase()} + ${p.runbook}`,
  };
}
