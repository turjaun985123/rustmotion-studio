import { describe, expect, it } from "vitest";
import {
  animationDurationMs, arrowNavigate, auditLabels, auditTheme, bidiIsolate,
  clampFontScale, contrastRatio, dictionaryCoverage, directionForLang,
  focusOrder, fromBengaliDigits, logicalAlign, makeTranslator,
  needsIsolation, nextFocus, parseHexColor, pluralCategory, rovingTabIndex,
  scaledFontPx, startTour, textDirection, toBengaliDigits, tourAdvance,
  tourBack, tourProgress, tourResumeStep, tourSkip, wcagLevel,
  type TourStep,
} from "./packAccess";

describe("contrast", () => {
  it("black on white is 21:1, same color is 1:1", () => {
    const black = parseHexColor("#000") as never;
    const white = parseHexColor("#ffffff") as never;
    expect(contrastRatio(black, white)).toBeCloseTo(21, 0);
    expect(contrastRatio(white, white)).toBeCloseTo(1);
    expect(parseHexColor("red")).toBeNull();
    expect(wcagLevel(21)).toBe("AAA");
    expect(wcagLevel(4.6)).toBe("AA");
    expect(wcagLevel(2)).toBe("fail");
  });
  it("theme audit flags low contrast and unparseable", () => {
    const results = auditTheme([
      { name: "body", fg: "#111111", bg: "#ffffff" },
      { name: "faint", fg: "#bbbbbb", bg: "#ffffff" },
      { name: "broken", fg: "nope", bg: "#fff" },
    ]);
    expect(results.map((r) => r.pass)).toEqual([true, false, false]);
    expect(results[2]?.level).toBe("unparseable");
  });
});

describe("focus", () => {
  it("tab order: positive first, skips disabled/hidden/negative", () => {
    const order = focusOrder([
      { id: "a", tabIndex: 0 },
      { id: "b", tabIndex: 2 },
      { id: "c", tabIndex: 1 },
      { id: "d", tabIndex: 0, disabled: true },
      { id: "e", tabIndex: -1 },
      { id: "f", tabIndex: 0, hidden: true },
    ]);
    expect(order).toEqual(["c", "b", "a"]);
  });
  it("nextFocus wraps; roving tabindex; arrow navigation", () => {
    expect(nextFocus(["a", "b"], "b", 1)).toBe("a");
    expect(nextFocus(["a", "b"], "b", 1, false)).toBe("b");
    expect(nextFocus([], null, 1)).toBeNull();
    expect(rovingTabIndex(["a", "b"], "b")).toEqual({ a: -1, b: 0 });
    expect(arrowNavigate(["a", "b", "c"], "a", "ArrowRight")).toBe("b");
    expect(arrowNavigate(["a", "b", "c"], "c", "ArrowRight")).toBe("c");
    expect(arrowNavigate(["a", "b", "c"], "b", "Home")).toBe("a");
    expect(arrowNavigate(["a", "b"], "a", "ArrowDown", "vertical")).toBe("b");
  });
  it("label audit, motion, font scale", () => {
    const issues = auditLabels([
      { id: "save", label: "Save" },
      { id: "icon", iconOnly: true },
      { id: "x", label: "x" },
    ]);
    expect(issues.map((i) => i.id)).toContain("icon");
    expect(issues.map((i) => i.id)).toContain("x");
    expect(animationDurationMs({ reducedMotion: true, animationsEnabled: true }, 300)).toBe(0);
    expect(animationDurationMs({ reducedMotion: false, animationsEnabled: true }, 300)).toBe(300);
    expect(clampFontScale(3)).toBe(1.6);
    expect(scaledFontPx(10, 1.25)).toBe(12.5);
  });
});

describe("localization", () => {
  it("direction, alignment, bidi", () => {
    expect(directionForLang("ar-EG")).toBe("rtl");
    expect(directionForLang("bn")).toBe("ltr");
    expect(logicalAlign("start", "rtl")).toBe("right");
    expect(logicalAlign("start", "ltr")).toBe("left");
    expect(textDirection("আমি স্কুলে যাচ্ছি")).toBe("ltr");
    expect(textDirection("مرحبا")).toBe("rtl");
    expect(textDirection("123")).toBe("neutral");
    expect(needsIsolation("مرحبا", "ltr")).toBe(true);
    expect(bidiIsolate("x")).toContain("x");
  });
  it("plurals and Bengali digits", () => {
    expect(pluralCategory("en", 1)).toBe("one");
    expect(pluralCategory("en", 2)).toBe("other");
    expect(pluralCategory("bn", 0)).toBe("one");
    expect(pluralCategory("bn", 5)).toBe("other");
    expect(pluralCategory("ar", 2)).toBe("two");
    expect(pluralCategory("ar", 5)).toBe("few");
    expect(pluralCategory("ja", 1)).toBe("other");
    expect(toBengaliDigits("2026")).toBe("২০২৬");
    expect(fromBengaliDigits("২০২৬")).toBe("2026");
  });
  it("translator fallback, interpolation, plurals, missing, coverage", () => {
    const tr = makeTranslator(
      { hello: "হ্যালো {name}", "files.one": "{count} ফাইল", "files.other": "{count} ফাইলসমূহ" },
      { hello: "Hello {name}", bye: "Bye" },
      "bn",
    );
    expect(tr.t("hello", { name: "বন্ধু" })).toBe("হ্যালো বন্ধু");
    expect(tr.t("bye")).toBe("Bye");
    expect(tr.t("files", { count: 3 })).toBe("3 ফাইলসমূহ");
    expect(tr.t("missing.key")).toBe("missing.key");
    expect(tr.missing()).toEqual(["missing.key"]);
    const coverage = dictionaryCoverage({ a: "1" }, { a: "1", b: "2" });
    expect(coverage).toMatchObject({ total: 2, translated: 1, percent: 50 });
  });
});

describe("onboarding tour", () => {
  const steps: TourStep[] = [
    { id: "s1", titleKey: "t1", bodyKey: "b1" },
    { id: "s2", titleKey: "t2", bodyKey: "b2" },
  ];
  it("advance/back/skip/progress/resume", () => {
    let state = startTour();
    state = tourAdvance(state, steps);
    expect(state.completed).toEqual(["s1"]);
    expect(tourProgress(state, steps)).toBe(0.5);
    expect(tourResumeStep(state, steps)).toBe(1);
    state = tourAdvance(state, steps);
    expect(state.finished).toBe(true);
    expect(tourProgress(state, steps)).toBe(1);
    expect(tourBack(state).stepIndex).toBe(1);
    expect(tourSkip(startTour()).skipped).toBe(true);
    expect(tourAdvance(tourSkip(startTour()), steps).completed).toEqual([]);
  });
});
