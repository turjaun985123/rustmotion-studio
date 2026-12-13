// Trust panel (Domain H D06): privacy/retention checklist,
// review-thread state (packInspector.threadCounts) and Bangla
// dictionary coverage (packAccess.dictionaryCoverage). Consent
// changes dispatch a session command.

import { useMemo } from "react";
import { dictionaryCoverage } from "./packAccess";
import { threadCounts, type ReviewComment } from "./packInspector";
import {
  DispatchButton,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
  type PanelStrings,
} from "./panelShared";

export const TRUST_STRINGS = {
  en: {
    title: "Trust & privacy",
    openThreads: "Open review threads",
    resolvedThreads: "Resolved review threads",
    banglaCoverage: "Bangla string coverage",
    retention: "Data retention",
    localOnly: "Local only — no cloud copy",
    cloud: "Cloud copy enabled",
    setLocalOnly: "Switch to local only",
    checklist: "Privacy checklist",
  },
  bn: {
    title: "আস্থা ও গোপনীয়তা",
    openThreads: "খোলা পর্যালোচনা থ্রেড",
    resolvedThreads: "সমাধান হওয়া পর্যালোচনা থ্রেড",
    banglaCoverage: "বাংলা স্ট্রিং কভারেজ",
    retention: "ডেটা সংরক্ষণ",
    localOnly: "শুধু স্থানীয় — ক্লাউড কপি নেই",
    cloud: "ক্লাউড কপি সক্রিয়",
    setLocalOnly: "শুধু স্থানীয়তে যান",
    checklist: "গোপনীয়তা চেকলিস্ট",
  },
} as const;

export interface TrustPanelProps extends PanelBaseProps {
  comments?: readonly ReviewComment[];
  referenceStrings?: PanelStrings;
  banglaStrings?: PanelStrings;
  cloudCopy?: boolean;
  checklist?: readonly { id: string; label: string; done: boolean }[];
}

export function TrustPanel(props: TrustPanelProps) {
  const t = panelText(props.lang, TRUST_STRINGS.en, TRUST_STRINGS.bn);
  const threads = threadCounts(props.comments ?? []);
  const coverage = useMemo(
    () =>
      dictionaryCoverage(
        props.banglaStrings ?? {},
        props.referenceStrings ?? {},
      ),
    [props.banglaStrings, props.referenceStrings],
  );
  return (
    <PanelShell id="trust" title={t("title")} lang={props.lang}>
      <Metrics
        items={[
          [t("openThreads"), String(threads.open)],
          [t("resolvedThreads"), String(threads.resolved)],
          [t("banglaCoverage"), `${coverage.percent}%`],
          [t("retention"), props.cloudCopy ? t("cloud") : t("localOnly")],
        ]}
      />
      {(props.checklist ?? []).length > 0 ? (
        <ul aria-label={t("checklist")}>
          {(props.checklist ?? []).map((item) => (
            <li key={item.id}>
              <span aria-hidden="true">{item.done ? "✓" : "○"}</span>{" "}
              {item.label}
            </li>
          ))}
        </ul>
      ) : null}
      {props.cloudCopy ? (
        <DispatchButton
          lang={props.lang}
          command="trust_privacy_apply"
          args={{ cloudCopy: false }}
          onDispatch={props.onDispatch}
          undoable={false}
        >
          {t("setLocalOnly")}
        </DispatchButton>
      ) : null}
    </PanelShell>
  );
}
