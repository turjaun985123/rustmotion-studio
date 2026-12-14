// WASM plugin execution host (RM-1909).
//
// WASM is the default portable extension format. The Rust
// side (crates/rm-plugin/src/wasm_plugin.rs) owns the format:
// manifest defaulting, package validation, import
// confinement allowlist, checksum. This host is where plugin
// code actually executes: the browser/Node WebAssembly
// engine, with only the granted imports supplied and the
// RM-1841 budget enforced (module size, memory maximum for
// import-memory plugins, startup timing). A plugin that
// imports anything ungranted fails instantiation — the
// engine is the confinement boundary, not a policy check.
//
// Plugin ABI v1 (mirrors wasm_plugin.rs): exports
// `run: (i32) -> i32`; may import `env.log: (i32) -> ()`
// (capability "log"), `env.host_call: (i32, i32) -> i32`
// (capability "host_call", host-supplied), `env.memory`
// (host-created, capped).

import {
  createLimitedMemory,
  instantiateWithBudget,
  resolveBudget,
} from "./wasm-budget.js";

export const PLUGIN_RUN_EXPORT = "run";
export const ALLOWED_PLUGIN_IMPORTS = Object.freeze([
  "env.log",
  "env.host_call",
  "env.memory",
]);

export class WasmPluginError extends Error {
  constructor(code, message) {
    super(message);
    this.name = "WasmPluginError";
    this.code = code;
  }
}

/**
 * Check a manifest object declares the default portable
 * format. Missing kind/entry default to wasm/plugin.wasm,
 * exactly like the Rust manifest parser; an explicit
 * non-wasm kind is refused by this host.
 */
export function resolvePluginManifest(manifest) {
  if (!manifest || typeof manifest !== "object") {
    throw new WasmPluginError("PLUGIN_INVALID_MANIFEST", "manifest must be an object");
  }
  const kind = manifest.kind || "wasm";
  if (kind !== "wasm") {
    throw new WasmPluginError(
      "PLUGIN_NOT_WASM",
      "plugin kind '" + kind + "' is not the default portable 'wasm' format"
    );
  }
  const entry = manifest.entry || { type: "wasm", module: "plugin.wasm" };
  if (entry.type !== "wasm" || typeof entry.module !== "string" || !entry.module.endsWith(".wasm")) {
    throw new WasmPluginError(
      "PLUGIN_INVALID_MANIFEST",
      "wasm plugin entry must be {type: 'wasm', module: '<name>.wasm'}"
    );
  }
  return { ...manifest, kind, entry };
}

/**
 * Load and instantiate a WASM plugin.
 *
 * opts: {
 *   manifest,               // validated via resolvePluginManifest
 *   capabilities: ["log"],  // grants; default none
 *   hostCall: (a, b) => n,  // required iff "host_call" granted
 *   onLog: (word) => {},    // sink for env.log (default: collect)
 *   budget, now,            // RM-1841 budget + clock injection
 * }
 * Returns { manifest, run(inputWord) -> outputWord, logs,
 *           startupMs, memory }.
 */
export async function loadWasmPlugin(bytes, opts = {}) {
  const manifest = resolvePluginManifest(opts.manifest || {});
  const capabilities = new Set(opts.capabilities || []);
  const budget = resolveBudget(opts.budget);
  const logs = [];

  const env = {};
  // Memory is always host-created and capped; a plugin that
  // defines its own memory simply never imports this.
  const memory = createLimitedMemory(budget, opts.initialMemoryPages || 1);
  env.memory = memory;
  if (capabilities.has("log")) {
    env.log = (word) => {
      logs.push(word);
      if (typeof opts.onLog === "function") opts.onLog(word);
    };
  }
  if (capabilities.has("host_call")) {
    if (typeof opts.hostCall !== "function") {
      throw new WasmPluginError(
        "PLUGIN_HOST_CALL_MISSING",
        "capability 'host_call' granted but no opts.hostCall supplied"
      );
    }
    env.host_call = (a, b) => opts.hostCall(a, b) | 0;
  }

  let instance;
  let startupMs;
  try {
    ({ instance, startupMs } = await instantiateWithBudget(bytes, {
      imports: { env },
      budget,
      now: opts.now,
    }));
  } catch (error) {
    if (error && error.name === "WasmBudgetError") throw error;
    // LinkError here almost always means the plugin imports
    // something ungranted — confinement working as designed.
    throw new WasmPluginError(
      "PLUGIN_INSTANTIATE_FAILED",
      "plugin failed to instantiate (ungranted import?): " + error.message
    );
  }

  const run = instance.exports[PLUGIN_RUN_EXPORT];
  if (typeof run !== "function") {
    throw new WasmPluginError(
      "PLUGIN_MISSING_RUN_EXPORT",
      "wasm plugin must export '" + PLUGIN_RUN_EXPORT + "' (ABI v1)"
    );
  }

  return {
    manifest,
    logs,
    startupMs,
    memory,
    run(inputWord) {
      return run(inputWord | 0) | 0;
    },
  };
}
