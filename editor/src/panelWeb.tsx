// Web panel (Domain F D06): capability tier, bundle plan, embed
// code and deep link over web.ts logic. Capabilities are injected
// props (the integrator probes the browser), so this panel is
// pure and testable; it does not claim WebGPU proof.

import { useMemo, useState } from "react";
import { NATIVE_VS_WEB, bundlePlan, deepLink, embedCode, selectTier } from "./web";
import {
  DispatchButton,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const WEB_STRINGS = {
  en: {
    title: "Web runtime",
    tier: "Capability tier",
    bundleFiles: "Bundle files",
    bundleUrl: "Deployed bundle URL",
    frame: "Frame",
    deepLink: "Deep link",
    embed: "Embed code",
    comparison: "Native vs web",
    exportWeb: "Export web bundle",
  },
  bn: {
    title: "ওয়েব রানটাইম",
    tier: "সক্ষমতার স্তর",
    bundleFiles: "বান্ডল ফাইল",
    bundleUrl: "ডিপ্লয় করা বান্ডলের URL",
    frame: "ফ্রেম",
    deepLink: "ডিপ লিংক",
    embed: "এমবেড কোড",
    comparison: "নেটিভ বনাম ওয়েব",
    exportWeb: "ওয়েব বান্ডল রপ্তানি করুন",
  },
} as const;

export interface WebPanelProps extends PanelBaseProps {
  projectName?: string;
  webgpu?: boolean;
  webgl2?: boolean;
}

export function WebRuntimePanel(props: WebPanelProps) {
  const t = panelText(props.lang, WEB_STRINGS.en, WEB_STRINGS.bn);
  const project = props.projectName || "web-showcase";
  const tier = selectTier(props.webgpu === true, props.webgl2 === true);
  const plan = useMemo(() => bundlePlan(project), [project]);
  const [bundleUrl, setBundleUrl] = useState("");
  const [frame, setFrame] = useState(30);
  return (
    <PanelShell id="web" title={t("title")} lang={props.lang}>
      <Metrics
        items={[
          [t("tier"), tier],
          [t("bundleFiles"), plan.files.join(", ")],
        ]}
      />
      <p>
        <code>{plan.command}</code>
      </p>
      <ul>
        {plan.notes.map((note) => (
          <li key={note}>{note}</li>
        ))}
      </ul>
      <label>
        {t("bundleUrl")}{" "}
        <input
          type="url"
          value={bundleUrl}
          size={42}
          placeholder="https://example.com/scene/"
          onChange={(e) => setBundleUrl(e.target.value)}
        />
      </label>{" "}
      <label>
        {t("frame")}{" "}
        <input
          type="number"
          min={0}
          value={frame}
          style={{ width: 72 }}
          onChange={(e) => setFrame(Number(e.target.value) || 0)}
        />
      </label>
      {bundleUrl ? (
        <>
          <p>
            {t("deepLink")}: <code>{deepLink(bundleUrl, frame)}</code>
          </p>
          <p>{t("embed")}</p>
          <pre aria-label={t("embed")}>{embedCode(bundleUrl)}</pre>
        </>
      ) : null}
      <table aria-label={t("comparison")}>
        <tbody>
          {NATIVE_VS_WEB.map(([area, native, web]) => (
            <tr key={area}>
              <th scope="row">{area}</th>
              <td>{native}</td>
              <td>{web}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <DispatchButton
        lang={props.lang}
        command="web_runtime_apply"
        args={{ project, tier }}
        onDispatch={props.onDispatch}
        undoable={false}
      >
        {t("exportWeb")}
      </DispatchButton>
    </PanelShell>
  );
}
