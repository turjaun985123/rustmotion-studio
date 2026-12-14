// Phase F integrator mount test: the E+F surface panel
// renders all 40 resolveSurface plans with mount decisions,
// ARIA labels (EN + BN) and honest fallback text.

import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { EfSurfacePanel } from "./efSurfacePanel";

describe("EfSurfacePanel mount (D06/D17/D30)", () => {
  it("Tauri: all 40 surfaces mount as panels with audit clean", () => {
    const html = renderToStaticMarkup(<EfSurfacePanel lang="en" tauri />);
    expect(html).toContain('data-testid="ef-surfaces"');
    expect(html.match(/data-ws=/g)).toHaveLength(40);
    expect(html.match(/data-mount="panel"/g)).toHaveLength(40);
    expect(html).toContain("40 panel · 0 readonly · 0 blocked");
    expect(html).toContain("audit issues 0");
    expect(html).toContain('aria-label="Viewport"');
    // Phase G mount: 120 separated cell records + 40 D34 plans.
    expect(html).toContain('data-testid="ef-cell-evidence"');
    expect(html).toContain("120 cell-grade records (D06/D17/D30)");
    expect(html).toContain("cell audit issues 0");
    expect(html.match(/data-cell=/g)).toHaveLength(120);
    expect(html.match(/data-low-resource=/g)).toHaveLength(40);
    // Domain E fix phase: SurfaceGate mounted on live plans.
    expect(html).toContain('data-testid="ef-enforced-summary"');
    expect(html).toContain("SurfaceGate enforced 40/40 plans");
    expect(html.match(/data-enforced=/g)).toHaveLength(40);
    expect(html).toContain("telemetry opt-in off");
  });

  it("browser demo: editable surfaces readonly, XR blocked, BN labels", () => {
    const html = renderToStaticMarkup(
      <EfSurfacePanel lang="bn" tauri={false} />,
    );
    expect(html.match(/data-ws=/g)).toHaveLength(40);
    expect(html).toContain('data-mount="readonly"');
    expect(html).toContain('data-mount="blocked"');
    expect(html).toContain("EF2_NO_SESSION");
    expect(html).toContain("EF2_XR_UNSUPPORTED");
    expect(html).toContain("টাইমলাইন");
    expect(html).toContain("audit issues 0");
  });
});
