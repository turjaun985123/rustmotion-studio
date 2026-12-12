// Wave 7: RMScript panel helpers (pure, unit-tested).
//
// Scripts execute in Rust (rm-script via rm-editor-bridge's
// EditorSession::run_script). The browser demo has no script
// engine and must never fake a run: bridge.runScript throws
// DEMO_SCRIPT_MESSAGE there instead of simulating execution.

/** Default editor contents: scene/object/dialogue builtins with
 * a Bangla dialogue line. Kept tiny so Dry-run is safe to try. */
export const SAMPLE_SCRIPT = `// RMScript: build a scene, then Run (or Dry-run to preview edits).
add_scene({id: "opening", duration_frames: 90});
add_object({
    scene: 1, id: "hero", kind: "sphere",
    position: vec3(0, 0.6, 0), scale: vec3(0.8, 0.8, 0.8),
    color: color("#f59e0b"),
});
add_dialogue({
    scene: 1, text: "আসসালামু আলাইকুম! আজ আমরা নতুন কিছু বানাব।",
    language: "bn", start_frame: 10, duration_frames: 60,
});
log("opening scene ready");
`;

/** Shown when a script is run outside the desktop app. */
export const DEMO_SCRIPT_MESSAGE =
  "Demo mode: RMScript runs in the desktop (Tauri) app — nothing was executed.";

/** Display shape for one finished script run (camelCase view of
 * the Rust ScriptOutcome; the session state travels separately
 * and is adopted by App, not rendered by the panel). */
export interface ScriptResult {
  output: unknown;
  logs: string[];
  editsApplied: number;
  dryRun: boolean;
}

/** Map the raw bridge outcome (snake_case, as serialized by
 * Rust) onto the panel's display shape. */
export function toScriptResult(outcome: {
  output: unknown;
  logs: string[];
  edits_applied: number;
  dry_run: boolean;
}): ScriptResult {
  return {
    output: outcome.output,
    logs: outcome.logs,
    editsApplied: outcome.edits_applied,
    dryRun: outcome.dry_run,
  };
}

/** Render a script's return value for the output area: strings
 * verbatim, null/undefined as empty (section hidden), anything
 * else as pretty JSON. Never throws on unserializable values. */
export function formatScriptOutput(output: unknown): string {
  if (output === null || output === undefined) return "";
  if (typeof output === "string") return output;
  try {
    return JSON.stringify(output, null, 2) ?? String(output);
  } catch {
    return "[unserializable output]";
  }
}
