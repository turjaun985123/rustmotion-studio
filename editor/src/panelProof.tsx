// Proof panel (D21-D25/D47-D49 surfaced at D06): diagnostics
// summary (packInspector) and gate checklist state supplied by
// the caller. The panel reports evidence; it never marks a gate
// green itself — CI is the judge.

import { useMemo } from "react";
import {
  diagnosticCounts,
  sortDiagnostics,
  type Diagnostic,
} from "./packInspector";
import {
  EmptyNote,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const PROOF_STRINGS = {
  en: {
    title: "Proof gates",
    errors: "Errors",
    warnings: "Warnings",
    infos: "Info",
    gates: "Gates",
    passed: "passed",
    failed: "failed",
    pending: "pending",
    diagnostics: "Diagnostics",
    noDiagnostics: "No diagnostics reported.",
  },
  bn: {
    title: "প্রমাণ গেট",
    errors: "ত্রুটি",
    warnings: "সতর্কতা",
    infos: "তথ্য",
    gates: "গেট",
    passed: "উত্তীর্ণ",
    failed: "ব্যর্থ",
    pending: "অপেক্ষমাণ",
    diagnostics: "নির্ণয় বার্তা",
    noDiagnostics: "কোনো নির্ণয় বার্তা নেই।",
  },
} as const;

export type ProofGateState = "passed" | "failed" | "pending";
export interface ProofGate {
  id: string;
  label: string;
  state: ProofGateState;
  evidence?: string;
}

export interface ProofPanelProps extends PanelBaseProps {
  diagnostics?: readonly Diagnostic[];
  gates?: readonly ProofGate[];
}

export function ProofPanel(props: ProofPanelProps) {
  const t = panelText(props.lang, PROOF_STRINGS.en, PROOF_STRINGS.bn);
  const diags = useMemo(
    () => sortDiagnostics(props.diagnostics ?? []),
    [props.diagnostics],
  );
  const counts = diagnosticCounts(diags);
  return (
    <PanelShell id="proof" title={t("title")} lang={props.lang}>
      <Metrics
        items={[
          [t("errors"), String(counts.error)],
          [t("warnings"), String(counts.warning)],
          [t("infos"), String(counts.info)],
        ]}
      />
      {(props.gates ?? []).length > 0 ? (
        <ul aria-label={t("gates")}>
          {(props.gates ?? []).map((gate) => (
            <li key={gate.id}>
              {gate.label}: <strong>{t(gate.state)}</strong>
              {gate.evidence ? <small> — {gate.evidence}</small> : null}
            </li>
          ))}
        </ul>
      ) : null}
      {diags.length === 0 ? (
        <EmptyNote lang={props.lang} text={t("noDiagnostics")} />
      ) : (
        <ol aria-label={t("diagnostics")}>
          {diags.map((d, i) => (
            <li key={`${d.line}-${d.column}-${i}`}>
              [{d.severity}] {d.line}:{d.column} {d.message}
              {d.code ? <code> {d.code}</code> : null}
            </li>
          ))}
        </ol>
      )}
    </PanelShell>
  );
}
