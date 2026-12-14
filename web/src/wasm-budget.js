// WASM memory limits + startup budgets (RM-1841).
//
// The JS enforcement half of the budget defined in Rust
// (crates/rm-web/src/budget.rs; defaults must stay in sync).
// Enforcement, honestly scoped:
// - Module size: refused before compile when over budget.
// - Import-memory modules (plugins): the host creates the
//   WebAssembly.Memory with `maximum` set, so growth past
//   the cap fails inside the engine — a real limit.
// - Define-memory modules (rm_web itself): the host cannot
//   cap memory the module defines, so the guard is an
//   allocation check before host writes plus a
//   post-instantiate size check with a typed error. It is
//   a budget gate, not an engine-enforced maximum, and is
//   reported as such.
// - Startup: compile+instantiate is timed with an injectable
//   clock; over-budget throws WasmBudgetError with a stable
//   `code`, after instantiation (the measurement is real;
//   the instance is discarded by the caller on throw).

export const WASM_PAGE_BYTES = 65536;

export const DEFAULT_WASM_BUDGET = Object.freeze({
  maxModuleBytes: 8 * 1024 * 1024,
  maxMemoryBytes: 256 * 1024 * 1024,
  maxStartupMs: 2000,
});

export class WasmBudgetError extends Error {
  constructor(code, message) {
    super(message);
    this.name = "WasmBudgetError";
    this.code = code;
  }
}

/** Merge + validate a caller budget over the defaults. */
export function resolveBudget(overrides = {}) {
  const budget = { ...DEFAULT_WASM_BUDGET, ...overrides };
  for (const key of ["maxModuleBytes", "maxMemoryBytes", "maxStartupMs"]) {
    if (!Number.isFinite(budget[key]) || budget[key] <= 0) {
      throw new WasmBudgetError(
        "WASM_BUDGET_INVALID",
        "budget." + key + " must be a positive number"
      );
    }
  }
  if (budget.maxMemoryBytes < WASM_PAGE_BYTES) {
    throw new WasmBudgetError(
      "WASM_BUDGET_INVALID",
      "budget.maxMemoryBytes is below one wasm page (" + WASM_PAGE_BYTES + ")"
    );
  }
  return budget;
}

export function pagesForBytes(bytes) {
  return Math.ceil(bytes / WASM_PAGE_BYTES);
}

export function maxMemoryPages(budget) {
  return Math.floor(budget.maxMemoryBytes / WASM_PAGE_BYTES);
}

export function checkModuleBytes(bytes, budget) {
  const len = bytes.byteLength !== undefined ? bytes.byteLength : bytes.length;
  if (len > budget.maxModuleBytes) {
    throw new WasmBudgetError(
      "WASM_MODULE_TOO_LARGE",
      "module is " + len + " bytes; budget is " + budget.maxModuleBytes + " bytes"
    );
  }
  return len;
}

export function checkMemoryBytes(bytes, budget) {
  if (bytes > budget.maxMemoryBytes) {
    throw new WasmBudgetError(
      "WASM_MEMORY_LIMIT_EXCEEDED",
      "linear memory is " + bytes + " bytes; budget is " + budget.maxMemoryBytes + " bytes"
    );
  }
  return bytes;
}

export function checkStartupMs(elapsedMs, budget) {
  if (elapsedMs > budget.maxStartupMs) {
    throw new WasmBudgetError(
      "WASM_STARTUP_BUDGET_EXCEEDED",
      "instantiate took " + elapsedMs + " ms; budget is " + budget.maxStartupMs + " ms"
    );
  }
  return elapsedMs;
}

/**
 * Create the capped memory for an import-memory module.
 * `initialPages` defaults to 1 and may not exceed the cap.
 */
export function createLimitedMemory(budget, initialPages = 1) {
  const maximum = maxMemoryPages(budget);
  if (initialPages > maximum) {
    throw new WasmBudgetError(
      "WASM_MEMORY_LIMIT_EXCEEDED",
      "initial memory " + initialPages + " pages exceeds cap " + maximum + " pages"
    );
  }
  return new WebAssembly.Memory({ initial: initialPages, maximum });
}

/**
 * Allocation guard for host writes into a module's memory:
 * refuses when current size + `bytes` would pass the cap.
 * Returns the byte offset the allocation would start at
 * (current end); the caller performs its own grow/write.
 */
export function guardAllocation(memory, bytes, budget) {
  const current = memory.buffer.byteLength;
  checkMemoryBytes(current + bytes, budget);
  return current;
}

/**
 * Instantiate `bytes` under a budget: size gate first, then
 * timed compile+instantiate, then memory + startup checks.
 * `opts.now` injects the clock (tests); `opts.imports` is the
 * import object. Returns { instance, module, startupMs,
 * memoryBytes } where memoryBytes is the exported memory
 * size when the module exports `memory`, else null.
 */
export async function instantiateWithBudget(bytes, opts = {}) {
  const budget = resolveBudget(opts.budget);
  const now = opts.now || (() => performance.now());
  checkModuleBytes(bytes, budget);
  const started = now();
  const { instance, module } = await WebAssembly.instantiate(bytes, opts.imports || {});
  const startupMs = now() - started;
  let memoryBytes = null;
  if (instance.exports.memory instanceof WebAssembly.Memory) {
    memoryBytes = instance.exports.memory.buffer.byteLength;
    checkMemoryBytes(memoryBytes, budget);
  }
  checkStartupMs(startupMs, budget);
  return { instance, module, startupMs, memoryBytes, budget };
}
