// Performance panel (C/F D12 surfaced at D06): frame-time stats
// and quality-tier suggestion over packLayout.frameStats. No
// performance number is claimed for hardware not measured here —
// the panel only summarises samples the caller supplies.

import { useMemo, useState } from "react";
import { frameStats, suggestQualityTier } from "./packLayout";
import {
  DispatchButton,
  EmptyNote,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const PERF_STRINGS = {
  en: {
    title: "Performance",
    budget: "Frame budget (ms)",
    samples: "Samples",
    mean: "Mean (ms)",
    p50: "p50 (ms)",
    p95: "p95 (ms)",
    max: "Max (ms)",
    overBudget: "Over budget",
    tier: "Suggested quality tier",
    applyTier: "Apply suggested tier",
    noSamples: "No frame samples measured yet.",
  },
  bn: {
    title: "পারফরম্যান্স",
    budget: "ফ্রেম বাজেট (মিলিসেকেন্ড)",
    samples: "নমুনা",
    mean: "গড় (মিলিসেকেন্ড)",
    p50: "p50 (মিলিসেকেন্ড)",
    p95: "p95 (মিলিসেকেন্ড)",
    max: "সর্বোচ্চ (মিলিসেকেন্ড)",
    overBudget: "বাজেটের বেশি",
    tier: "প্রস্তাবিত মানের স্তর",
    applyTier: "প্রস্তাবিত স্তর প্রয়োগ করুন",
    noSamples: "এখনো কোনো ফ্রেম নমুনা মাপা হয়নি।",
  },
} as const;

export interface PerfPanelProps extends PanelBaseProps {
  frameMs?: readonly number[];
}

const fmt = (n: number) => n.toFixed(2);

export function PerfPanel(props: PerfPanelProps) {
  const t = panelText(props.lang, PERF_STRINGS.en, PERF_STRINGS.bn);
  const [budget, setBudget] = useState(16.7);
  const stats = useMemo(
    () => frameStats(props.frameMs ?? [], budget),
    [props.frameMs, budget],
  );
  const tier = suggestQualityTier(stats);
  return (
    <PanelShell id="perf" title={t("title")} lang={props.lang}>
      <label>
        {t("budget")}{" "}
        <input
          type="number"
          min={1}
          step={0.1}
          value={budget}
          onChange={(e) => setBudget(Number(e.target.value) || 16.7)}
        />
      </label>
      {stats.count === 0 ? (
        <EmptyNote lang={props.lang} text={t("noSamples")} />
      ) : (
        <>
          <Metrics
            items={[
              [t("samples"), String(stats.count)],
              [t("mean"), fmt(stats.meanMs)],
              [t("p50"), fmt(stats.p50Ms)],
              [t("p95"), fmt(stats.p95Ms)],
              [t("max"), fmt(stats.maxMs)],
              [t("overBudget"), String(stats.overBudget)],
              [t("tier"), tier],
            ]}
          />
          <DispatchButton
            lang={props.lang}
            command="performance_budget_apply"
            args={{ tier }}
            onDispatch={props.onDispatch}
          >
            {t("applyTier")}
          </DispatchButton>
        </>
      )}
    </PanelShell>
  );
}
