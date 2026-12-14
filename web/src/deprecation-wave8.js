// Adoption Wave 8 D46 (F leg): deprecation warning
// for the legacy JS `state()` alias of `getState()`.
// Counting: docs/mega/adopt-shared-wave8.md.
//
// The coordinator wires this into web/src/rustmotion.js
// (exact lines in the doc): `state()` calls
// warnDeprecatedState() before delegating, and
// web/src/rustmotion.d.ts marks `state()` with
// `@deprecated Use getState() instead.` The alias
// keeps working; the warning fires once per page so
// hot loops are not spammed.

export const STATE_DEPRECATION_WARNING =
  "state() is deprecated; use getState()";

let warned = false;

/**
 * Warn once that `state()` is deprecated.
 * Returns true when this call emitted the warning,
 * false when it was already emitted. `logger` is
 * injectable for tests; defaults to console.
 */
export function warnDeprecatedState(logger = console) {
  if (warned) return false;
  warned = true;
  if (logger && typeof logger.warn === "function") {
    logger.warn(STATE_DEPRECATION_WARNING);
  }
  return true;
}

/** Test hook: re-arm the warn-once latch. */
export function resetDeprecatedStateWarningForTests() {
  warned = false;
}

/**
 * Wave 8 D45 JS API pin (F13/F17/F19): the public
 * names whose signatures are pinned verbatim in
 * crates/rm-session/src/adopt_shared_wave8.rs
 * (JS_PINS) and editor/src/adoptWave8.test.tsx.
 */
export const WAVE8_JS_API_PIN = Object.freeze({
  F13: "convertThreeScene",
  F17: "captions",
  F19: "hashBytes",
});
