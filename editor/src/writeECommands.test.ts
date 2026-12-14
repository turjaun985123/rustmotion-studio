import { describe, expect, it } from "vitest";
import { EDITOR_PROFILES } from "./writeECatalog";
import {
  commandSpec, evaluateMcpCall, mcpToolSpec, parseCli,
  planCommand, renderCliResult, scriptBinding, validateScriptCall,
} from "./writeECommands";

describe("writeE commands D04/D05/D07/D29", () => {
  it("D04 plan validates, inverses, rejects stale/inspect-patch", () => {
    for (const p of EDITOR_PROFILES) {
      const spec = commandSpec(p.id);
      expect(spec.apply).toBe(p.command);
      const field = p.fields[0];
      const ok = planCommand(p.id,
        { command: p.command, targetId: "t1", patch: { [field]: "new" }, expectedVersion: 3 },
        { version: 3, values: { [field]: "old" } });
      expect(ok.ok).toBe(true);
      expect(ok.inverse).toEqual({ [field]: "old" });
      expect(planCommand(p.id,
        { command: p.command, targetId: "t1", patch: {}, expectedVersion: 2 },
        { version: 3, values: {} }).ok).toBe(false);
      expect(planCommand(p.id,
        { command: p.inspectCommand, targetId: "t1", patch: { [field]: 1 }, expectedVersion: 3 },
        { version: 3, values: {} }).ok).toBe(false);
      expect(planCommand(p.id,
        { command: p.command, targetId: "t1", patch: { nope: 1 }, expectedVersion: 3 },
        { version: 3, values: {} }).ok).toBe(false);
    }
  });

  it("D05 binding honours write/read/none + capability", () => {
    for (const p of EDITOR_PROFILES) {
      const b = scriptBinding(p.id);
      expect(b.access).toBe(p.scriptAccess);
      if (p.scriptAccess === "none") {
        expect(validateScriptCall(p.id, { fn: "editor.x", mutating: false, capabilities: [] })).not.toEqual([]);
      } else if (p.scriptAccess === "read") {
        expect(validateScriptCall(p.id, { fn: b.fn, mutating: true, capabilities: [p.capability] })).not.toEqual([]);
        expect(validateScriptCall(p.id, { fn: b.fn, mutating: false, capabilities: [] })).toEqual([]);
      } else {
        expect(validateScriptCall(p.id, { fn: b.fn, mutating: true, capabilities: [] })).not.toEqual([]);
        expect(validateScriptCall(p.id, { fn: b.fn, mutating: true, capabilities: [p.capability] })).toEqual([]);
      }
    }
  });

  it("D07 MCP schema + approval gate for destructive WS", () => {
    for (const p of EDITOR_PROFILES) {
      const spec = mcpToolSpec(p.id);
      expect(spec.approvalRequired).toBe(p.destructive);
      expect(evaluateMcpCall(p.id, { args: {}, approved: true, mutating: false }).allowed).toBe(false);
      const args = { command: p.command, targetId: "t1" };
      expect(evaluateMcpCall(p.id, { args, approved: false, mutating: true }).allowed)
        .toBe(!p.destructive);
      expect(evaluateMcpCall(p.id, { args, approved: true, mutating: true }).allowed).toBe(true);
    }
  });

  it("D29 CLI parse + machine-readable render", () => {
    for (const p of EDITOR_PROFILES) {
      const inv = parseCli(["rm", "editor", p.slug, "inspect", "t1", "--json"], p.id);
      expect(inv).toMatchObject({ ws: p.id, verb: "inspect", json: true });
      expect(parseCli(["rm", "editor", p.slug, "bogus", "t1"], p.id)).toHaveProperty("error");
      expect(parseCli(["rm", "editor", "nope", "inspect", "t1"], p.id)).toHaveProperty("error");
      const json = renderCliResult(p.id, { ok: true, version: 2, issues: [] }, true);
      expect(JSON.parse(json).ws).toBe(p.id);
      expect(renderCliResult(p.id, { ok: false, version: 2, issues: ["x"] }, false)).toContain("failed");
    }
  });
});
