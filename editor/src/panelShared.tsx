// Phase C editor panels — shared shell for the pack panels.
//
// Contract (docs/mega/surfaces-guide.md, D06 editor surface):
// - No UI-only mutations: every mutating affordance names the
//   session command it dispatches (`data-command` + onDispatch).
// - Undo honesty: panels state the undo hint next to mutations.
// - EN/Bangla chrome strings via packAccess.makeTranslator with
//   English fallback; project content is never translated.
// - Accessible by construction: labelled <section>, real buttons
//   and inputs with labels, status/alert live regions, progress
//   bars with aria values. Real screen-reader verdict is the
//   user's (standing law), not claimed here.
//
// Integrator mounts these in App.tsx; this slice edits no App.

import type { ReactNode } from "react";
import type { Lang } from "./i18n";
import { dictionaryCoverage, makeTranslator } from "./packAccess";

export type { Lang };

/** Dispatch a named session command (D04). Panels never mutate
 *  project state directly; the integrator wires this to the
 *  session so journal/undo/approval rules apply. */
export type PanelDispatch = (
  command: string,
  args?: Readonly<Record<string, unknown>>,
) => void;

export interface PanelBaseProps {
  lang: Lang;
  onDispatch?: PanelDispatch;
}

export type PanelStrings = Readonly<Record<string, string>>;

/** Translator for one panel's EN/BN dictionaries. Missing Bangla
 *  keys fall back to English and are reported by coverage tests. */
export function panelText(
  lang: Lang,
  en: PanelStrings,
  bn: PanelStrings,
): (key: string, vars?: Readonly<Record<string, string | number>>) => string {
  return makeTranslator(lang === "bn" ? bn : en, en, lang).t;
}

/** Bangla coverage of a panel dictionary (100 = fully translated). */
export function panelCoverage(en: PanelStrings, bn: PanelStrings): number {
  return dictionaryCoverage(bn, en).percent;
}

const SHARED_EN: PanelStrings = {
  empty: "Nothing here yet.",
  undoHint: "Undoable from Edit history.",
  irreversible: "Not undoable — confirmation required.",
  dispatchUnavailable: "Read-only preview: no session connected.",
  issues: "Issues",
  ok: "OK",
};
const SHARED_BN: PanelStrings = {
  empty: "এখনো এখানে কিছু নেই।",
  undoHint: "সম্পাদনা ইতিহাস থেকে পূর্বাবস্থায় ফেরানো যাবে।",
  irreversible: "পূর্বাবস্থায় ফেরানো যাবে না — নিশ্চিতকরণ প্রয়োজন।",
  dispatchUnavailable: "শুধু-পড়া প্রিভিউ: কোনো সেশন সংযুক্ত নেই।",
  issues: "সমস্যা",
  ok: "ঠিক আছে",
};
export const PANEL_SHARED_STRINGS = { en: SHARED_EN, bn: SHARED_BN } as const;

export function sharedText(lang: Lang) {
  return panelText(lang, SHARED_EN, SHARED_BN);
}

/** Labelled panel section. `id` is the stable panel id used by
 *  the dock layout (packLayout) and the registry below. */
export function PanelShell(props: {
  id: string;
  title: string;
  lang: Lang;
  children: ReactNode;
}) {
  const headingId = `panel-${props.id}-title`;
  return (
    <section
      className="panel-body"
      data-testid={`panel-${props.id}`}
      aria-labelledby={headingId}
      lang={props.lang === "bn" ? "bn" : "en"}
    >
      <h3 id={headingId}>{props.title}</h3>
      {props.children}
    </section>
  );
}

export function EmptyNote({ lang, text }: { lang: Lang; text?: string }) {
  return <p role="status">{text ?? sharedText(lang)("empty")}</p>;
}

/** Validation issue list; empty list renders an OK status. */
export function IssueList(props: {
  lang: Lang;
  issues: readonly string[];
  label?: string;
}) {
  const t = sharedText(props.lang);
  if (props.issues.length === 0) {
    return <p role="status">{props.label ?? t("issues")}: {t("ok")}</p>;
  }
  return (
    <div role="alert">
      <p>{props.label ?? t("issues")}</p>
      <ul>
        {props.issues.map((issue, i) => (
          <li key={`${i}-${issue}`}>{issue}</li>
        ))}
      </ul>
    </div>
  );
}

/** Definition-list metrics (label/value pairs). */
export function Metrics(props: {
  items: readonly (readonly [string, string])[];
}) {
  return (
    <dl>
      {props.items.map(([label, value]) => (
        <div key={label}>
          <dt>{label}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}

/** A mutating affordance bound to its session command. Disabled
 *  (with the reason visible) when no session is connected, so a
 *  preview never fakes a mutation. */
export function DispatchButton(props: {
  lang: Lang;
  command: string;
  args?: Readonly<Record<string, unknown>>;
  onDispatch?: PanelDispatch;
  undoable?: boolean;
  children: ReactNode;
}) {
  const t = sharedText(props.lang);
  const disabled = props.onDispatch === undefined;
  return (
    <span>
      <button
        type="button"
        data-command={props.command}
        disabled={disabled}
        onClick={() => props.onDispatch?.(props.command, props.args)}
      >
        {props.children}
      </button>{" "}
      <small>
        {disabled
          ? t("dispatchUnavailable")
          : props.undoable === false
            ? t("irreversible")
            : t("undoHint")}
      </small>
    </span>
  );
}

/** Accessible progress bar (0..1 fraction, clamped). */
export function Progress(props: { label: string; fraction: number }) {
  const pct = Math.round(Math.min(1, Math.max(0, props.fraction)) * 100);
  return (
    <span>
      <span
        role="progressbar"
        aria-label={props.label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={pct}
      >
        {pct}%
      </span>
    </span>
  );
}

// ----------------------------------------------------------------
// Registry: the 12 Phase C pack panels and their D06 mapping.
// `domain`/`range` are Plan 3 domains; cross-cutting slices
// (perf/proof/security/plugin/trust) name the domain whose
// workstreams they surface, per docs/mega/c-editor-cells.md.
// `inspectCommand`/`applyCommand` follow the surfaces-guide
// floor naming (<slug>_inspect / <slug>_apply); real session
// commands with better names win when the integrator wires them.
// ----------------------------------------------------------------

export interface PanelRegistryEntry {
  id: string;
  slug: string;
  domain: string;
  inspectCommand: string;
  applyCommand: string;
}

const entry = (id: string, slug: string, domain: string): PanelRegistryEntry => ({
  id,
  slug,
  domain,
  inspectCommand: `${slug}_inspect`,
  applyCommand: `${slug}_apply`,
});

export const PANEL_REGISTRY: readonly PanelRegistryEntry[] = [
  entry("agent", "agent_studio", "A"),
  entry("pipeline", "pipeline_jobs", "G"),
  entry("perf", "performance_budget", "C/F"),
  entry("security", "security_capability", "H"),
  entry("plugin", "plugin_ui", "H/E19"),
  entry("trust", "trust_privacy", "H"),
  entry("proof", "proof_gates", "A-H"),
  entry("production", "production_delivery", "G"),
  entry("script", "script_runtime", "B"),
  entry("render", "render_graph", "C"),
  entry("rig", "rig_editor", "D"),
  entry("web", "web_runtime", "F"),
];

export function panelEntry(id: string): PanelRegistryEntry | undefined {
  return PANEL_REGISTRY.find((p) => p.id === id);
}
