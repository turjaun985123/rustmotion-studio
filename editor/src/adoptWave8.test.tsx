// Adoption Wave 8 D06 editor panels (22 cells) +
// D46 JS deprecation helper / D45 JS pin source
// checks. Counting: docs/mega/adopt-shared-wave8.md.
// Panels SSR-render EN+BN here; mounting in App.tsx
// is the coordinator wiring specified in the doc.
// Only mounting/rendering is counted; the
// screen-reader verdict stays the user's.

import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import deprecationJs from "../../web/src/deprecation-wave8.js?raw";
import rustmotionJs from "../../web/src/rustmotion.js?raw";
import rustmotionDts from "../../web/src/rustmotion.d.ts?raw";
import { WAVE8_PANELS, WAVE8_STRINGS, Wave8Panel } from "./panelWave8";
import { panelCoverage } from "./panelShared";

const html = (node: ReactNode) => renderToStaticMarkup(<>{node}</>);

const EXPECTED_RM = [
  "RM-4156", "RM-4206", "RM-4456", "RM-4656", "RM-4706", "RM-4806",
  "RM-5156", "RM-5856", "RM-5906", "RM-5956",
  "RM-8306", "RM-8456", "RM-8506", "RM-8656",
  "RM-9056", "RM-9156", "RM-9506", "RM-9656", "RM-9706", "RM-9856",
  "RM-9906", "RM-9956",
];

describe("Wave 8 D06 panels", () => {
  it("carries exactly the 22 counted cells, distinct per workstream", () => {
    expect(WAVE8_PANELS).toHaveLength(22);
    expect(WAVE8_PANELS.map((row) => row.rm)).toEqual(EXPECTED_RM);
    expect(new Set(WAVE8_PANELS.map((row) => row.id)).size).toBe(22);
    expect(new Set(WAVE8_PANELS.map((row) => row.ws)).size).toBe(22);
    expect(new Set(WAVE8_PANELS.map((row) => row.titleEn)).size).toBe(22);
    expect(new Set(WAVE8_PANELS.map((row) => row.titleBn)).size).toBe(22);
    expect(panelCoverage(WAVE8_STRINGS.en, WAVE8_STRINGS.bn)).toBe(100);
  });

  it("SSR-renders every section EN and BN with its RM id", () => {
    const en = html(<Wave8Panel lang="en" />);
    const bn = html(<Wave8Panel lang="bn" />);
    for (const row of WAVE8_PANELS) {
      expect(en).toContain(`data-testid="panel-${row.id}"`);
      expect(en).toContain(row.titleEn);
      expect(en).toContain(row.rm);
      expect(bn).toContain(`data-testid="panel-${row.id}"`);
      expect(bn).toContain(row.titleBn);
      expect(bn).toContain(row.rm);
    }
    // No subject connected: honest empty note, no
    // invented numbers.
    expect(en).toContain(WAVE8_STRINGS.en.noSubject);
    expect(bn).toContain(WAVE8_STRINGS.bn.noSubject);
  });

  it("renders measured subject summaries when connected", () => {
    const subjects = Object.fromEntries(
      WAVE8_PANELS.map((row, index) => [
        row.ws,
        { kind: `kind-${row.ws}`, units: index + 1, digest: `digest-${row.ws}` },
      ]),
    );
    const en = html(<Wave8Panel lang="en" subjects={subjects} />);
    for (const row of WAVE8_PANELS) {
      expect(en).toContain(`kind-${row.ws}`);
      expect(en).toContain(`digest-${row.ws}`);
    }
    expect(en).not.toContain(WAVE8_STRINGS.en.noSubject);
  });
});

describe("Wave 8 D46/D45 web surfaces", () => {
  it("ships the warn-once state() deprecation helper", () => {
    expect(deprecationJs).toContain("state() is deprecated; use getState()");
    expect(deprecationJs).toContain("export function warnDeprecatedState");
  });

  it("pins the F13/F17/F19 JS signatures verbatim", () => {
    // F13 RM-7645, F17 RM-7845, F19 RM-7945.
    expect(rustmotionJs).toContain("convertThreeScene(scene) {");
    expect(rustmotionDts).toContain(
      "convertThreeScene(scene: Record<string, unknown>): ThreeConvertResult;",
    );
    expect(rustmotionJs).toContain("captions: state.captions,");
    expect(rustmotionDts).toContain("captions?: boolean;");
    expect(rustmotionJs).toContain("hashBytes(bytes, sha256) {");
    expect(rustmotionDts).toContain(
      "hashBytes(bytes: Uint8Array | ArrayBuffer, sha256: string)",
    );
  });
});
