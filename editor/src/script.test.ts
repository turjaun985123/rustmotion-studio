import { describe, expect, it } from "vitest";
import {
  DEMO_SCRIPT_MESSAGE,
  SAMPLE_SCRIPT,
  formatScriptOutput,
  toScriptResult,
} from "./script";

describe("RMScript sample", () => {
  it("uses the scene/object/dialogue builtins with a Bangla string", () => {
    expect(SAMPLE_SCRIPT).toContain('add_scene({id: "opening"');
    expect(SAMPLE_SCRIPT).toContain('add_object({');
    expect(SAMPLE_SCRIPT).toContain('add_dialogue({');
    // Bangla block U+0980–U+09FF present in the dialogue line.
    expect(SAMPLE_SCRIPT).toMatch(/[ঀ-৿]/);
  });

  it("demo message never claims execution happened", () => {
    expect(DEMO_SCRIPT_MESSAGE).toContain("nothing was executed");
    expect(DEMO_SCRIPT_MESSAGE).toContain("desktop");
  });
});

describe("toScriptResult", () => {
  it("maps the snake_case bridge outcome onto the display shape", () => {
    expect(
      toScriptResult({
        output: { scenes: 1 },
        logs: ["ready"],
        edits_applied: 3,
        dry_run: true,
      }),
    ).toEqual({
      output: { scenes: 1 },
      logs: ["ready"],
      editsApplied: 3,
      dryRun: true,
    });
  });
});

describe("formatScriptOutput", () => {
  it("passes strings through verbatim", () => {
    expect(formatScriptOutput("হ্যালো")).toBe("হ্যালো");
  });

  it("renders null/undefined as empty so the section hides", () => {
    expect(formatScriptOutput(null)).toBe("");
    expect(formatScriptOutput(undefined)).toBe("");
  });

  it("pretty-prints structured output as JSON", () => {
    expect(formatScriptOutput({ edits: 2, ok: true })).toBe(
      '{\n  "edits": 2,\n  "ok": true\n}',
    );
    expect(formatScriptOutput(42)).toBe("42");
  });

  it("never throws on unserializable output", () => {
    const circular: Record<string, unknown> = {};
    circular.self = circular;
    expect(formatScriptOutput(circular)).toBe("[unserializable output]");
  });
});
