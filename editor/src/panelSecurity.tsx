// Security panel (Domain H D06): capability grants, accessible-
// name audit (packAccess.auditLabels) and a telemetry sanitizer
// preview (packLayout.sanitizeTelemetry) so the user sees exactly
// what would leave the machine before opting in.

import { useMemo } from "react";
import { auditLabels, type LabelledControl } from "./packAccess";
import {
  sanitizeTelemetry,
  telemetryAllowed,
  type TelemetryEvent,
} from "./packLayout";
import {
  DispatchButton,
  EmptyNote,
  IssueList,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const SECURITY_STRINGS = {
  en: {
    title: "Security & capabilities",
    capabilities: "Granted capabilities",
    labelIssues: "Accessible-name issues",
    telemetryPreview: "Telemetry preview (sanitized)",
    telemetryOff: "Telemetry is off — nothing is sent.",
    optIn: "Opt in to telemetry",
    optOut: "Opt out of telemetry",
    noCapabilities: "No capabilities granted.",
  },
  bn: {
    title: "নিরাপত্তা ও সক্ষমতা",
    capabilities: "অনুমোদিত সক্ষমতা",
    labelIssues: "অ্যাক্সেসযোগ্য নামের সমস্যা",
    telemetryPreview: "টেলিমেট্রি প্রিভিউ (পরিষ্কার করা)",
    telemetryOff: "টেলিমেট্রি বন্ধ — কিছুই পাঠানো হয় না।",
    optIn: "টেলিমেট্রিতে সম্মতি দিন",
    optOut: "টেলিমেট্রি থেকে সরে আসুন",
    noCapabilities: "কোনো সক্ষমতা অনুমোদিত নয়।",
  },
} as const;

export interface SecurityPanelProps extends PanelBaseProps {
  capabilities?: readonly string[];
  controls?: readonly LabelledControl[];
  telemetryOptIn?: boolean;
  telemetrySample?: TelemetryEvent;
}

export function SecurityPanel(props: SecurityPanelProps) {
  const t = panelText(props.lang, SECURITY_STRINGS.en, SECURITY_STRINGS.bn);
  const caps = props.capabilities ?? [];
  const labelIssues = useMemo(
    () => auditLabels(props.controls ?? []).map((i) => `${i.id}: ${i.issue}`),
    [props.controls],
  );
  const sample = props.telemetrySample ?? { name: "panel_open", props: {} };
  const allowed = telemetryAllowed(props.telemetryOptIn === true, sample);
  const preview = sanitizeTelemetry(sample);
  return (
    <PanelShell id="security" title={t("title")} lang={props.lang}>
      {caps.length === 0 ? (
        <EmptyNote lang={props.lang} text={t("noCapabilities")} />
      ) : (
        <Metrics items={[[t("capabilities"), caps.join(", ")]]} />
      )}
      <IssueList lang={props.lang} issues={labelIssues} label={t("labelIssues")} />
      <p>{t("telemetryPreview")}</p>
      {allowed === null ? (
        <p role="status">{t("telemetryOff")}</p>
      ) : null}
      <pre aria-label={t("telemetryPreview")}>
        {JSON.stringify(preview, null, 2)}
      </pre>
      <DispatchButton
        lang={props.lang}
        command="security_capability_apply"
        args={{ telemetryOptIn: !(props.telemetryOptIn === true) }}
        onDispatch={props.onDispatch}
      >
        {props.telemetryOptIn ? t("optOut") : t("optIn")}
      </DispatchButton>
    </PanelShell>
  );
}
