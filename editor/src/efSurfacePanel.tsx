// Phase F integrator mount: D06/D17/D30 surface plans for
// domains E+F, rendered in the App Packs tab. Every
// workstream surface gets a live mount decision from
// `resolveSurface` (panel / readonly / blocked with typed
// code + fallback text), ARIA role + EN/BN label, lang/dir,
// keyboard contract and reduced-motion duration. Blocked or
// readonly surfaces stay visible with their reason — never
// silently dropped. Screen-reader / real-display verdicts
// remain the user's; this mount is the wiring, not that proof.

import { WORKSTREAM_ROWS } from "./evidence2EfCatalog";
import {
  auditSurfacePlans,
  resolveWorkspace,
  type SurfaceEnv,
} from "./evidence2EfSurface";
import {
  allCellEvidence,
  auditCellEvidence,
} from "./evidence3EfCells";
import {
  lowResourcePlan,
  statusSnapshot,
} from "./evidence3EfRemaining";
import { SurfaceGate } from "./proofCdefEnforce";
import type { Lang } from "./i18n";

export function EfSurfacePanel(props: { lang: Lang; tauri: boolean }) {
  const reducedMotion =
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const env: SurfaceEnv = {
    host: props.tauri ? "tauri" : "browser",
    lang: props.lang,
    session: props.tauri,
    reducedMotion,
  };
  const plans = resolveWorkspace(
    WORKSTREAM_ROWS.map((row) => row.id),
    env,
  );
  const issues = auditSurfacePlans(plans);
  // Phase G: separated D06/D17/D30 cell-grade records,
  // per-workstream low-resource (D34) plans at canvas2d,
  // and the D16 status snapshot over the live plans.
  const cellEvidence = allCellEvidence();
  const cellIssues = auditCellEvidence(cellEvidence);
  const snapshot = statusSnapshot(plans);
  const lowResource = WORKSTREAM_ROWS.map((row) =>
    lowResourcePlan(row.id, { tier: "canvas2d" }),
  );
  // Domain E fix phase: route every live plan through the
  // h-cdef SurfaceGate (D13 measured plan bytes admitted +
  // bounded cache, D15 provenance chain over the actual
  // plan, D20 evidence migration, D44 allowlist export).
  // Telemetry opt-in stays OFF: no consent surface exists,
  // so no D36 event is queued or claimed.
  const gate = new SurfaceGate(false);
  const enforced = WORKSTREAM_ROWS.map((row) => ({
    ws: row.id,
    result: gate.enforceSurface(row.id, env, {
      actorRole: "packs-panel",
      extraStateBytes: 0,
      durationMs: 0,
      rawRecord: { ws: row.id },
    }),
  }));
  const enforcedOk = enforced.filter((e) => e.result.ok).length;
  const count = (mount: string) =>
    plans.filter((plan) => plan.mount === mount).length;
  return (
    <section
      className="panel ef-surfaces"
      data-testid="ef-surfaces"
      aria-label={
        props.lang === "bn"
          ? "E+F সারফেস (D06/D17/D30)"
          : "E+F surfaces (D06/D17/D30)"
      }
    >
      <h3>{props.lang === "bn" ? "E+F সারফেস" : "E+F surfaces"}</h3>
      <p className="muted">
        {count("panel")} panel · {count("readonly")} readonly ·{" "}
        {count("blocked")} blocked · audit issues {issues.length}
      </p>
      <p className="muted" data-testid="ef-cell-evidence">
        {cellEvidence.length} cell-grade records (D06/D17/D30) ·
        cell audit issues {cellIssues.length} · snapshot{" "}
        {snapshot.total} plans, blocked{" "}
        {snapshot.blockedWorkstreams.join(",") || "none"}
      </p>
      <ul className="plain" data-testid="ef-cell-records">
        {cellEvidence.map((record) => (
          <li
            key={`${record.ws}-${record.dim}`}
            data-cell={record.cell}
            data-dim={record.dim}
          >
            <strong>
              {record.ws} {record.dim} RM-{record.cell}
            </strong>{" "}
            <span className="muted">{record.proof[0]}</span>{" "}
            <span className="muted">#{record.hash}</span>
          </li>
        ))}
      </ul>
      <ul className="plain" data-testid="ef-low-resource">
        {lowResource.map((plan) => (
          <li key={plan.ws} data-low-resource={plan.ws}>
            <strong>{plan.ws} D34</strong> <span>{plan.mode}</span>{" "}
            <span className="muted">{plan.losses.join("; ")}</span>
          </li>
        ))}
      </ul>
      <p className="muted" data-testid="ef-enforced-summary">
        SurfaceGate enforced {enforcedOk}/{enforced.length} plans
        (D13/D15/D20/D44; telemetry opt-in off, D36 unclaimed) ·
        cache {gate.cacheStats().entries} entries /{" "}
        {gate.cacheStats().bytes}B · denied {gate.deniedCount()}
      </p>
      <ul className="plain" data-testid="ef-enforced">
        {enforced.map(({ ws, result }) => (
          <li key={ws} data-enforced={ws}>
            <strong>{ws} gate</strong>{" "}
            {result.ok ? (
              <span className="muted">
                {result.value.payloadBytes}B/
                {result.value.budgetBytes}B · provenance #
                {result.value.provenanceIndex}{" "}
                {result.value.provenanceHash} · migrated{" "}
                {result.value.migratedHash} · export{" "}
                {Object.keys(result.value.exportRecord).join(",")}
              </span>
            ) : (
              <span className="muted">
                denied: {result.problems.join("; ")}
              </span>
            )}
          </li>
        ))}
      </ul>
      <ul className="plain">
        {plans.map((plan) => (
          <li
            key={plan.ws}
            data-ws={plan.ws}
            data-mount={plan.mount}
            role={plan.aria.role}
            aria-label={plan.aria.label}
            lang={plan.aria.lang}
            dir={plan.aria.dir}
            style={{ transitionDuration: `${plan.motionMs}ms` }}
          >
            <strong>
              {plan.ws} {plan.aria.label}
            </strong>{" "}
            <span>{plan.mount}</span>{" "}
            <span className="muted">{plan.panel}</span>
            {plan.fallback ? (
              <span>
                {" "}
                {plan.fallback} ({plan.code})
              </span>
            ) : null}{" "}
            <span className="muted">{plan.keyboard}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
