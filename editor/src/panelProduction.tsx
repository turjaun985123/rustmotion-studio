// Production panel (Domain G D06): delivery presets, caption
// reading-speed verdict and batch command preview over
// finishing.ts logic. Export dispatches a session command; the
// previewed CLI text is shown verbatim, never executed here.

import { useMemo, useState } from "react";
import {
  DELIVERY_PRESETS,
  aspectLabel,
  batchCommand,
  captionCps,
  captionVerdict,
  exportCommand,
  presetByName,
} from "./finishing";
import {
  DispatchButton,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const PRODUCTION_STRINGS = {
  en: {
    title: "Production & delivery",
    preset: "Delivery preset",
    aspect: "Aspect",
    codec: "Codec",
    captionSpeed: "Caption speed (chars/s)",
    captionOk: "readable",
    captionFast: "too fast",
    exportNow: "Export with preset",
    batchPreview: "Batch command preview",
  },
  bn: {
    title: "প্রোডাকশন ও ডেলিভারি",
    preset: "ডেলিভারি প্রিসেট",
    aspect: "অনুপাত",
    codec: "কোডেক",
    captionSpeed: "ক্যাপশন গতি (অক্ষর/সেকেন্ড)",
    captionOk: "পড়া যায়",
    captionFast: "খুব দ্রুত",
    exportNow: "প্রিসেট দিয়ে রপ্তানি করুন",
    batchPreview: "ব্যাচ কমান্ড প্রিভিউ",
  },
} as const;

export interface ProductionPanelProps extends PanelBaseProps {
  projectName?: string;
  captionText?: string;
  captionSeconds?: number;
}

export function ProductionPanel(props: ProductionPanelProps) {
  const t = panelText(props.lang, PRODUCTION_STRINGS.en, PRODUCTION_STRINGS.bn);
  const project = props.projectName || "untitled";
  const [presetName, setPresetName] = useState("final");
  const preset = presetByName(presetName) ?? DELIVERY_PRESETS[0];
  const cps = useMemo(
    () => captionCps(props.captionText ?? "", props.captionSeconds ?? 0),
    [props.captionText, props.captionSeconds],
  );
  const verdict = captionVerdict(cps);
  return (
    <PanelShell id="production" title={t("title")} lang={props.lang}>
      <label>
        {t("preset")}{" "}
        <select
          value={presetName}
          onChange={(e) => setPresetName(e.target.value)}
        >
          {DELIVERY_PRESETS.map((p) => (
            <option key={p.name} value={p.name}>
              {p.name} — {p.description}
            </option>
          ))}
        </select>
      </label>
      <Metrics
        items={[
          [t("aspect"), aspectLabel(preset)],
          [t("codec"), `${preset.codec}/${preset.container}`],
          [
            t("captionSpeed"),
            `${Number.isFinite(cps) ? cps.toFixed(1) : "∞"} (${
              verdict === "ok" ? t("captionOk") : t("captionFast")
            })`,
          ],
        ]}
      />
      <p>
        <code>{exportCommand(project, preset.name, "all")}</code>
      </p>
      <p>{t("batchPreview")}</p>
      <p>
        <code>{batchCommand(project, [preset.name])}</code>
      </p>
      <DispatchButton
        lang={props.lang}
        command="production_delivery_apply"
        args={{ preset: preset.name, project }}
        onDispatch={props.onDispatch}
        undoable={false}
      >
        {t("exportNow")}
      </DispatchButton>
    </PanelShell>
  );
}
