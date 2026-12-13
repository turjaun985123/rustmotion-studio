// Script panel (Domain B D06): RMScript source, sorted
// diagnostics and last-run output. Run/dry-run dispatch session
// commands; without a session the demo message is shown and
// nothing is faked as executed (script.ts law).

import { useMemo, useState } from "react";
import {
  diagnosticCounts,
  sortDiagnostics,
  type Diagnostic,
} from "./packInspector";
import {
  DEMO_SCRIPT_MESSAGE,
  SAMPLE_SCRIPT,
  formatScriptOutput,
  type ScriptResult,
} from "./script";
import {
  DispatchButton,
  IssueList,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const SCRIPT_STRINGS = {
  en: {
    title: "RMScript",
    source: "Script source",
    run: "Run script",
    dryRun: "Dry-run (preview edits)",
    output: "Output",
    logs: "Logs",
    editsApplied: "Edits applied",
    errors: "Errors",
    warnings: "Warnings",
  },
  bn: {
    title: "RMScript",
    source: "স্ক্রিপ্ট সোর্স",
    run: "স্ক্রিপ্ট চালান",
    dryRun: "ড্রাই-রান (সম্পাদনা প্রিভিউ)",
    output: "আউটপুট",
    logs: "লগ",
    editsApplied: "প্রয়োগ করা সম্পাদনা",
    errors: "ত্রুটি",
    warnings: "সতর্কতা",
  },
} as const;

export interface ScriptPanelProps extends PanelBaseProps {
  initialSource?: string;
  diagnostics?: readonly Diagnostic[];
  result?: ScriptResult | null;
}

export function ScriptPanel(props: ScriptPanelProps) {
  const t = panelText(props.lang, SCRIPT_STRINGS.en, SCRIPT_STRINGS.bn);
  const [source, setSource] = useState(props.initialSource ?? SAMPLE_SCRIPT);
  const diags = useMemo(
    () => sortDiagnostics(props.diagnostics ?? []),
    [props.diagnostics],
  );
  const counts = diagnosticCounts(diags);
  const output = props.result ? formatScriptOutput(props.result.output) : "";
  return (
    <PanelShell id="script" title={t("title")} lang={props.lang}>
      <label>
        {t("source")}
        <textarea
          value={source}
          rows={10}
          cols={60}
          spellCheck={false}
          onChange={(e) => setSource(e.target.value)}
        />
      </label>
      <Metrics
        items={[
          [t("errors"), String(counts.error)],
          [t("warnings"), String(counts.warning)],
        ]}
      />
      <IssueList
        lang={props.lang}
        issues={diags.map(
          (d) => `${d.line}:${d.column} [${d.severity}] ${d.message}`,
        )}
        label={t("title")}
      />
      {props.onDispatch === undefined ? (
        <p role="status">{DEMO_SCRIPT_MESSAGE}</p>
      ) : null}
      <DispatchButton
        lang={props.lang}
        command="script_runtime_apply"
        args={{ source, dryRun: true }}
        onDispatch={props.onDispatch}
      >
        {t("dryRun")}
      </DispatchButton>{" "}
      <DispatchButton
        lang={props.lang}
        command="script_runtime_apply"
        args={{ source, dryRun: false }}
        onDispatch={props.onDispatch}
      >
        {t("run")}
      </DispatchButton>
      {props.result ? (
        <>
          <Metrics
            items={[[t("editsApplied"), String(props.result.editsApplied)]]}
          />
          {output ? (
            <>
              <p>{t("output")}</p>
              <pre aria-label={t("output")}>{output}</pre>
            </>
          ) : null}
          {props.result.logs.length > 0 ? (
            <ol aria-label={t("logs")}>
              {props.result.logs.map((line, i) => (
                <li key={i}>{line}</li>
              ))}
            </ol>
          ) : null}
        </>
      ) : null}
    </PanelShell>
  );
}
