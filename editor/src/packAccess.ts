// Plan 3 Domain E pack — E15 Accessibility + E16 Localization,
// plus onboarding tour model. Pure helpers: contrast, focus order,
// roving tabindex, aria audits, RTL/bidi, plural rules, i18n
// fallback/interpolation. Real screen-reader and real-display
// verdicts remain the user's; these prove the computable parts.

import { clamp } from "./packViewport";

// ----------------------------------------------------------------
// Contrast (WCAG 2.x relative luminance)
// ----------------------------------------------------------------

export interface Rgb { r: number; g: number; b: number }
export function parseHexColor(text: string): Rgb | null {
  const m = /^#?([0-9a-f]{6}|[0-9a-f]{3})$/i.exec(text.trim());
  if (!m) return null;
  let hex = m[1] as string;
  if (hex.length === 3) hex = hex.split("").map((c) => c + c).join("");
  return {
    r: parseInt(hex.slice(0, 2), 16),
    g: parseInt(hex.slice(2, 4), 16),
    b: parseInt(hex.slice(4, 6), 16),
  };
}

function channelLuminance(c: number): number {
  const s = c / 255;
  return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}
export function relativeLuminance(c: Rgb): number {
  return 0.2126 * channelLuminance(c.r)
    + 0.7152 * channelLuminance(c.g)
    + 0.0722 * channelLuminance(c.b);
}
export function contrastRatio(a: Rgb, b: Rgb): number {
  const la = relativeLuminance(a);
  const lb = relativeLuminance(b);
  const [hi, lo] = la >= lb ? [la, lb] : [lb, la];
  return (hi + 0.05) / (lo + 0.05);
}

export type WcagLevel = "fail" | "AA-large" | "AA" | "AAA";
export function wcagLevel(ratio: number, largeText = false): WcagLevel {
  if (ratio >= 7) return "AAA";
  if (ratio >= 4.5) return "AA";
  if (largeText && ratio >= 3) return "AA-large";
  if (ratio >= 3) return "AA-large";
  return "fail";
}

export interface ThemePair { name: string; fg: string; bg: string; largeText?: boolean }
export function auditTheme(pairs: readonly ThemePair[]): {
  name: string; ratio: number | null; level: WcagLevel | "unparseable"; pass: boolean;
}[] {
  return pairs.map((p) => {
    const fg = parseHexColor(p.fg);
    const bg = parseHexColor(p.bg);
    if (!fg || !bg) return { name: p.name, ratio: null, level: "unparseable" as const, pass: false };
    const ratio = contrastRatio(fg, bg);
    const level = wcagLevel(ratio, p.largeText);
    return { name: p.name, ratio, level, pass: level === "AA" || level === "AAA" || (p.largeText === true && level === "AA-large") };
  });
}

// ----------------------------------------------------------------
// Focus management
// ----------------------------------------------------------------

export interface Focusable {
  id: string;
  tabIndex: number;
  disabled?: boolean;
  hidden?: boolean;
}
/** Tab order: positive tabIndex first (ascending), then document order. */
export function focusOrder(items: readonly Focusable[]): string[] {
  const usable = items.filter((i) => !i.disabled && !i.hidden && i.tabIndex >= 0);
  const positive = usable.filter((i) => i.tabIndex > 0)
    .sort((a, b) => a.tabIndex - b.tabIndex);
  const zero = usable.filter((i) => i.tabIndex === 0);
  return [...positive, ...zero].map((i) => i.id);
}

export function nextFocus(order: readonly string[], current: string | null, dir: 1 | -1, wrap = true): string | null {
  if (order.length === 0) return null;
  const idx = current === null ? -1 : order.indexOf(current);
  if (idx < 0) return dir === 1 ? (order[0] as string) : (order[order.length - 1] as string);
  const next = idx + dir;
  if (next < 0 || next >= order.length) {
    return wrap ? (order[(next + order.length) % order.length] as string) : current;
  }
  return order[next] as string;
}

/** Roving tabindex for toolbars/lists: one item tabbable at a time. */
export function rovingTabIndex(ids: readonly string[], activeId: string): Record<string, number> {
  const out: Record<string, number> = {};
  for (const id of ids) out[id] = id === activeId ? 0 : -1;
  return out;
}

export function arrowNavigate(
  ids: readonly string[], current: string, key: string, orientation: "horizontal" | "vertical" = "horizontal",
): string {
  const idx = ids.indexOf(current);
  if (idx < 0 || ids.length === 0) return current;
  const forward = orientation === "horizontal" ? "ArrowRight" : "ArrowDown";
  const backward = orientation === "horizontal" ? "ArrowLeft" : "ArrowUp";
  if (key === forward) return ids[Math.min(ids.length - 1, idx + 1)] as string;
  if (key === backward) return ids[Math.max(0, idx - 1)] as string;
  if (key === "Home") return ids[0] as string;
  if (key === "End") return ids[ids.length - 1] as string;
  return current;
}

// ----------------------------------------------------------------
// Aria / label audit + motion + font scale
// ----------------------------------------------------------------

export interface LabelledControl {
  id: string;
  label?: string;
  ariaLabel?: string;
  role?: string;
  iconOnly?: boolean;
}
export function auditLabels(controls: readonly LabelledControl[]): { id: string; issue: string }[] {
  const issues: { id: string; issue: string }[] = [];
  for (const c of controls) {
    const name = (c.ariaLabel ?? c.label ?? "").trim();
    if (name === "") issues.push({ id: c.id, issue: "missing accessible name" });
    if (c.iconOnly && !c.ariaLabel) issues.push({ id: c.id, issue: "icon-only control needs aria-label" });
    if (name.length > 0 && name.length < 2) issues.push({ id: c.id, issue: "accessible name too short" });
  }
  return issues;
}

export interface MotionPrefs { reducedMotion: boolean; animationsEnabled: boolean }
export function animationDurationMs(prefs: MotionPrefs, baseMs: number): number {
  if (prefs.reducedMotion || !prefs.animationsEnabled) return 0;
  return Math.max(0, baseMs);
}

export const FONT_SCALE_MIN = 0.8;
export const FONT_SCALE_MAX = 1.6;
export const clampFontScale = (scale: number): number => clamp(scale, FONT_SCALE_MIN, FONT_SCALE_MAX);
export const scaledFontPx = (basePx: number, scale: number): number =>
  Math.round(basePx * clampFontScale(scale) * 10) / 10;

// ----------------------------------------------------------------
// RTL / bidi / script detection (E16)
// ----------------------------------------------------------------

const RTL_LANGS = new Set(["ar", "he", "fa", "ur", "ps", "yi", "dv", "ckb"]);
export function directionForLang(lang: string): "ltr" | "rtl" {
  const base = lang.toLowerCase().split("-")[0] as string;
  return RTL_LANGS.has(base) ? "rtl" : "ltr";
}

/** Mirror a horizontal alignment for RTL layouts. */
export function logicalAlign(
  align: "start" | "end" | "center", dir: "ltr" | "rtl",
): "left" | "right" | "center" {
  if (align === "center") return "center";
  if (dir === "ltr") return align === "start" ? "left" : "right";
  return align === "start" ? "right" : "left";
}

const RTL_CHAR = /[\u0590-\u08FF\uFB1D-\uFDFF\uFE70-\uFEFF]/;
const LTR_CHAR = /[A-Za-z\u00C0-\u024F\u0980-\u09FF]/; // incl. Bengali block
export function textDirection(text: string): "ltr" | "rtl" | "neutral" {
  for (const ch of text) {
    if (RTL_CHAR.test(ch)) return "rtl";
    if (LTR_CHAR.test(ch)) return "ltr";
  }
  return "neutral";
}

/** Wrap user text in bidi isolates so mixed-script UI stays sane. */
export function bidiIsolate(text: string): string {
  return `\u2066${text}\u2069`;
}
export function needsIsolation(text: string, uiDir: "ltr" | "rtl"): boolean {
  const dir = textDirection(text);
  return dir !== "neutral" && dir !== uiDir;
}

// ----------------------------------------------------------------
// Plural rules + number formatting
// ----------------------------------------------------------------

export type PluralCategory = "zero" | "one" | "two" | "few" | "many" | "other";
export function pluralCategory(lang: string, n: number): PluralCategory {
  const base = lang.toLowerCase().split("-")[0];
  switch (base) {
    case "bn": // Bengali: one for 0 and 1
      return n === 0 || n === 1 ? "one" : "other";
    case "ar": {
      if (n === 0) return "zero";
      if (n === 1) return "one";
      if (n === 2) return "two";
      const mod = n % 100;
      if (mod >= 3 && mod <= 10) return "few";
      if (mod >= 11 && mod <= 99) return "many";
      return "other";
    }
    case "ru": case "uk": {
      const mod10 = n % 10;
      const mod100 = n % 100;
      if (mod10 === 1 && mod100 !== 11) return "one";
      if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return "few";
      return "many";
    }
    case "ja": case "zh": case "ko":
      return "other";
    default: // en and similar
      return n === 1 ? "one" : "other";
  }
}

const BENGALI_DIGITS = "০১২৩৪৫৬৭৮৯";
export function toBengaliDigits(text: string): string {
  return text.replace(/[0-9]/g, (d) => BENGALI_DIGITS[Number(d)] as string);
}
export function fromBengaliDigits(text: string): string {
  return text.replace(/[০-৯]/g, (d) => String(BENGALI_DIGITS.indexOf(d)));
}

// ----------------------------------------------------------------
// i18n dictionary
// ----------------------------------------------------------------

export type Dictionary = Readonly<Record<string, string>>;
export interface Translator {
  t: (key: string, vars?: Readonly<Record<string, string | number>>) => string;
  missing: () => string[];
}

export function makeTranslator(
  dict: Dictionary, fallback: Dictionary, pluralLang = "en",
): Translator {
  const missingKeys = new Set<string>();
  const lookup = (key: string): string | undefined => dict[key] ?? fallback[key];
  return {
    t(key, vars) {
      let template = lookup(key);
      if (template === undefined && vars && typeof vars.count === "number") {
        template = lookup(`${key}.${pluralCategory(pluralLang, vars.count)}`)
          ?? lookup(`${key}.other`);
      }
      if (template === undefined) {
        missingKeys.add(key);
        return key;
      }
      return template.replace(/\{(\w+)\}/g, (whole, name: string) =>
        vars && name in vars ? String(vars[name]) : whole);
    },
    missing: () => [...missingKeys].sort(),
  };
}

export function dictionaryCoverage(
  dict: Dictionary, reference: Dictionary,
): { total: number; translated: number; missingKeys: string[]; percent: number } {
  const keys = Object.keys(reference);
  const missingKeys = keys.filter((k) => !(k in dict)).sort();
  const translated = keys.length - missingKeys.length;
  return {
    total: keys.length,
    translated,
    missingKeys,
    percent: keys.length === 0 ? 100 : Math.round((translated / keys.length) * 100),
  };
}

// ----------------------------------------------------------------
// Onboarding tour model
// ----------------------------------------------------------------

export interface TourStep {
  id: string;
  titleKey: string;
  bodyKey: string;
  targetPanel?: string;
  required?: boolean;
}
export interface TourState {
  stepIndex: number;
  completed: readonly string[];
  skipped: boolean;
  finished: boolean;
}
export const startTour = (): TourState =>
  ({ stepIndex: 0, completed: [], skipped: false, finished: false });

export function tourAdvance(state: TourState, steps: readonly TourStep[]): TourState {
  if (state.finished || state.skipped) return state;
  const current = steps[state.stepIndex];
  const completed = current && !state.completed.includes(current.id)
    ? [...state.completed, current.id]
    : state.completed;
  const next = state.stepIndex + 1;
  return {
    stepIndex: Math.min(next, Math.max(0, steps.length - 1)),
    completed,
    skipped: false,
    finished: next >= steps.length,
  };
}
export function tourBack(state: TourState): TourState {
  return { ...state, stepIndex: Math.max(0, state.stepIndex - 1), finished: false };
}
export function tourSkip(state: TourState): TourState {
  return { ...state, skipped: true };
}
export function tourProgress(state: TourState, steps: readonly TourStep[]): number {
  if (steps.length === 0) return 1;
  if (state.finished) return 1;
  return clamp(state.completed.length / steps.length, 0, 1);
}
export function tourResumeStep(state: TourState, steps: readonly TourStep[]): number {
  const idx = steps.findIndex((s) => !state.completed.includes(s.id));
  return idx < 0 ? Math.max(0, steps.length - 1) : idx;
}
