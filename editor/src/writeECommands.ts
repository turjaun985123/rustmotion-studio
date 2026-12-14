// Write-all domain E: D04 command/session API, D05 RMScript
// API, D07 agent/MCP tool, D29 CLI surface, for E01..E20.
// Pure logic over writeECatalog profiles; no IO, no dispatch.
// Code-exists, unverified (CI judges). Still owed per cell:
// live-registry audit, runtime binding, MCP transport, CLI
// binary wiring — see docs/mega/w-e-cells.md.

import { hashE, requireProfile, stableJson } from "./writeECatalog";

// ---- D04: typed command/session API ----

export interface CommandSpec {
  ws: string;
  inspect: string;
  apply: string;
  entity: string;
  mutating: boolean;
  undoable: boolean;
  args: readonly string[];
  result: readonly string[];
}

export function commandSpec(ws: string): CommandSpec {
  const p = requireProfile(ws);
  return {
    ws: p.id,
    inspect: p.inspectCommand,
    apply: p.command,
    entity: p.entity,
    mutating: true,
    undoable: true,
    args: ["targetId", "patch", "expectedVersion"],
    result: ["ok", "version", "inverse", "issues"],
  };
}

export interface CommandRequest {
  command: string;
  targetId: string;
  patch: Record<string, unknown>;
  expectedVersion: number;
}

export interface CommandPlan {
  ok: boolean;
  issues: string[];
  /** Inverse patch restoring prior values (undo, D18 link). */
  inverse: Record<string, unknown> | null;
  event: string | null;
}

/** Validate an apply request against current state; never mutate. */
export function planCommand(
  ws: string,
  req: CommandRequest,
  current: { version: number; values: Record<string, unknown> },
): CommandPlan {
  const p = requireProfile(ws);
  const issues: string[] = [];
  if (req.command !== p.command && req.command !== p.inspectCommand)
    issues.push(`unknown command ${req.command} for ${p.id}`);
  if (!req.targetId) issues.push("targetId required");
  if (req.expectedVersion !== current.version)
    issues.push(`stale version ${req.expectedVersion} != ${current.version}`);
  const isInspect = req.command === p.inspectCommand;
  if (isInspect && Object.keys(req.patch).length > 0)
    issues.push("inspect command must not carry a patch");
  for (const k of Object.keys(req.patch))
    if (!p.fields.includes(k)) issues.push(`patch field ${k} not in ${p.schemaName}`);
  if (issues.length > 0) return { ok: false, issues, inverse: null, event: null };
  const inverse: Record<string, unknown> = {};
  for (const k of Object.keys(req.patch)) inverse[k] = current.values[k] ?? null;
  return {
    ok: true,
    issues: [],
    inverse: isInspect ? null : inverse,
    event: `${p.slug}.${isInspect ? "inspected" : "applied"}`,
  };
}

// ---- D05: RMScript API binding ----

export interface ScriptBinding {
  ws: string;
  fn: string; // "" when the workstream correctly has none
  access: "write" | "read" | "none";
  capability: string;
  example: string;
}

export function scriptBinding(ws: string): ScriptBinding {
  const p = requireProfile(ws);
  return {
    ws: p.id,
    fn: p.scriptFn,
    access: p.scriptAccess,
    capability: p.capability,
    example:
      p.scriptAccess === "none"
        ? `// ${p.id} ${p.title}: no RMScript binding by design`
        : `${p.scriptFn}({ targetId: "${p.entity}-1" })`,
  };
}

export function validateScriptCall(
  ws: string,
  call: { fn: string; mutating: boolean; capabilities: readonly string[] },
): string[] {
  const b = scriptBinding(ws);
  const issues: string[] = [];
  if (b.access === "none") {
    issues.push(`${ws} has no RMScript binding; call refused`);
    return issues;
  }
  if (call.fn !== b.fn) issues.push(`unknown script fn ${call.fn}`);
  if (call.mutating && b.access !== "write")
    issues.push(`${b.fn} is read-only; mutating call refused`);
  if (call.mutating && !call.capabilities.includes(b.capability))
    issues.push(`missing capability ${b.capability}`);
  return issues;
}

// ---- D07: agent / MCP tool ----

export interface McpToolSpec {
  ws: string;
  name: string;
  description: string;
  inputSchema: { type: "object"; required: string[]; properties: Record<string, { type: string }> };
  preconditions: readonly string[];
  approvalRequired: boolean;
  resultShape: readonly string[];
}

export function mcpToolSpec(ws: string): McpToolSpec {
  const p = requireProfile(ws);
  return {
    ws: p.id,
    name: `rustmotion_${p.slug.replace(/-/g, "_")}`,
    description: `${p.title}: inspect/apply ${p.entity} through the typed session command`,
    inputSchema: {
      type: "object",
      required: ["command", "targetId"],
      properties: {
        command: { type: "string" },
        targetId: { type: "string" },
        patch: { type: "object" },
        expectedVersion: { type: "number" },
      },
    },
    preconditions: ["session open", "target exists", "expectedVersion current"],
    approvalRequired: p.destructive,
    resultShape: ["ok", "version", "inverse", "issues"],
  };
}

export function evaluateMcpCall(
  ws: string,
  call: { args: Record<string, unknown>; approved: boolean; mutating: boolean },
): { allowed: boolean; issues: string[] } {
  const spec = mcpToolSpec(ws);
  const issues: string[] = [];
  for (const r of spec.inputSchema.required)
    if (!(r in call.args)) issues.push(`missing arg ${r}`);
  if (call.mutating && spec.approvalRequired && !call.approved)
    issues.push(`${spec.name}: destructive mutation needs human approval`);
  return { allowed: issues.length === 0, issues };
}

// ---- D29: CLI surface ----

export interface CliInvocation {
  ws: string;
  verb: "inspect" | "apply";
  targetId: string;
  json: boolean;
}

/** Parse `rm editor <slug> <inspect|apply> <targetId> [--json]`. */
export function parseCli(argv: readonly string[], ws: string): CliInvocation | { error: string } {
  const p = requireProfile(ws);
  const [a, b, slug, verb, targetId, ...rest] = argv;
  if (a !== "rm" || b !== "editor") return { error: "expected: rm editor <slug> <verb> <target>" };
  if (slug !== p.slug) return { error: `slug ${slug ?? ""} != ${p.slug}` };
  if (verb !== "inspect" && verb !== "apply") return { error: `unknown verb ${verb ?? ""}` };
  if (!targetId) return { error: "targetId required" };
  const unknown = rest.filter((x) => x !== "--json");
  if (unknown.length > 0) return { error: `unknown flags: ${unknown.join(" ")}` };
  return { ws: p.id, verb, targetId, json: rest.includes("--json") };
}

export function renderCliResult(
  ws: string,
  result: { ok: boolean; version: number; issues: readonly string[] },
  json: boolean,
): string {
  const p = requireProfile(ws);
  if (json)
    return stableJson({
      ws: p.id, slug: p.slug, ok: result.ok,
      version: result.version, issues: [...result.issues],
      hash: hashE(`${p.id}:${result.version}:${result.ok}`),
    });
  return result.ok
    ? `${p.slug}: ok (version ${result.version})`
    : `${p.slug}: failed: ${result.issues.join("; ")}`;
}
