// Adoption Wave 4, Domain E D35 editor leg (E18
// Performance and UX, RM-6885): the mounted PerfPanel
// (App.tsx pack-panel dock) suggests a quality tier from
// real frame-time samples via packLayout.frameStats +
// suggestQualityTier. This SSR test renders that exact
// component with sample sets crossing each tier boundary
// and asserts the suggested tier the user would see, in
// both languages. The per-workstream authored tier plans
// for all 20 E workstreams are counted in
// crates/rm-session/src/adopt_e_wave4.rs; this file is the
// editor-surface leg for E18 only and claims no extra
// cell. No hardware performance number is claimed: the
// samples below are supplied inputs, not measurements of
// the user's machine. See docs/mega/adopt-e-wave4.md.

import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { frameStats, suggestQualityTier } from "./packLayout";
import { PerfPanel, PERF_STRINGS } from "./panelPerf";
import { panelCoverage } from "./panelShared";

const noop = () => {};
const html = (node: ReactNode) => renderToStaticMarkup(<>{node}</>);

describe("D35 quality-tier suggestion on the mounted PerfPanel", () => {
  it("panel dictionary is fully translated", () => {
    expect(panelCoverage(PERF_STRINGS.en, PERF_STRINGS.bn)).toBe(100);
    expect(Object.keys(PERF_STRINGS.bn).sort()).toEqual(
      Object.keys(PERF_STRINGS.en).sort(),
    );
  });

  it("tier boundaries follow the frame budget", () => {
    expect(suggestQualityTier(frameStats([8, 9, 10]))).toBe("full");
    expect(suggestQualityTier(frameStats([20, 22, 24]))).toBe("half");
    expect(suggestQualityTier(frameStats([50, 55, 60]))).toBe("quarter");
    // Empty input is the no-samples state, never a tier claim
    // from invented data.
    expect(frameStats([]).count).toBe(0);
  });

  it("RM-6885 E18: PerfPanel renders the suggested tier per sample set", () => {
    const full = html(
      <PerfPanel lang="en" onDispatch={noop} frameMs={[8, 9, 10, 11]} />,
    );
    expect(full).toContain('aria-labelledby="panel-perf-title"');
    expect(full).toContain("Performance");
    expect(full).toContain("Suggested quality tier");
    expect(full).toContain("full");

    const half = html(
      <PerfPanel lang="en" onDispatch={noop} frameMs={[20, 22, 24, 26]} />,
    );
    expect(half).toContain("half");

    const quarter = html(
      <PerfPanel lang="bn" onDispatch={noop} frameMs={[50, 55, 60, 65]} />,
    );
    expect(quarter).toContain('lang="bn"');
    expect(quarter).toContain("পারফরম্যান্স");
    expect(quarter).toContain("প্রস্তাবিত মানের স্তর");
    expect(quarter).toContain("quarter");
  });

  it("no samples renders the empty state, not a tier", () => {
    const empty = html(<PerfPanel lang="en" onDispatch={noop} frameMs={[]} />);
    expect(empty).toContain("No frame samples measured yet.");
    expect(empty).not.toContain("Suggested quality tier");
  });
});
