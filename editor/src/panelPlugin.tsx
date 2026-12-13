// Plugin panel (H06/E19 D06): installed plugins plus panel-
// registration validation over packLayout.validatePluginPanel.
// Enable/disable dispatches a session command; a plugin panel is
// never hosted unsandboxed from here.

import { useMemo } from "react";
import type { PluginInfo } from "./collab";
import {
  PLUGIN_UI_API_VERSION,
  validatePluginPanel,
  type PluginPanel as PluginPanelRegistration,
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

export const PLUGIN_STRINGS = {
  en: {
    title: "Plugins",
    apiVersion: "Plugin UI API version",
    enabled: "Enabled",
    disabled: "Disabled",
    enable: "Enable",
    disable: "Disable",
    registrationIssues: "Panel registration issues",
    noPlugins: "No plugins installed.",
  },
  bn: {
    title: "প্লাগইন",
    apiVersion: "প্লাগইন UI API সংস্করণ",
    enabled: "সক্রিয়",
    disabled: "নিষ্ক্রিয়",
    enable: "সক্রিয় করুন",
    disable: "নিষ্ক্রিয় করুন",
    registrationIssues: "প্যানেল নিবন্ধনের সমস্যা",
    noPlugins: "কোনো প্লাগইন ইনস্টল করা নেই।",
  },
} as const;

export interface PluginPanelProps extends PanelBaseProps {
  plugins?: readonly PluginInfo[];
  registration?: PluginPanelRegistration;
  existingPanelIds?: ReadonlySet<string>;
}

export function PluginPanel(props: PluginPanelProps) {
  const t = panelText(props.lang, PLUGIN_STRINGS.en, PLUGIN_STRINGS.bn);
  const plugins = props.plugins ?? [];
  const issues = useMemo(
    () =>
      props.registration
        ? validatePluginPanel(
            props.registration,
            props.existingPanelIds ?? new Set(),
          )
        : [],
    [props.registration, props.existingPanelIds],
  );
  return (
    <PanelShell id="plugin" title={t("title")} lang={props.lang}>
      <Metrics items={[[t("apiVersion"), String(PLUGIN_UI_API_VERSION)]]} />
      {plugins.length === 0 ? (
        <EmptyNote lang={props.lang} text={t("noPlugins")} />
      ) : (
        <ul aria-label={t("title")}>
          {plugins.map((plugin) => (
            <li key={plugin.id}>
              {plugin.name} <small>v{plugin.version}</small> —{" "}
              {plugin.enabled ? t("enabled") : t("disabled")}{" "}
              <small>({plugin.capabilities.join(", ")})</small>{" "}
              <DispatchButton
                lang={props.lang}
                command="plugin_ui_apply"
                args={{ pluginId: plugin.id, enabled: !plugin.enabled }}
                onDispatch={props.onDispatch}
              >
                {plugin.enabled ? t("disable") : t("enable")}
              </DispatchButton>
            </li>
          ))}
        </ul>
      )}
      {props.registration ? (
        <IssueList
          lang={props.lang}
          issues={issues}
          label={t("registrationIssues")}
        />
      ) : null}
    </PanelShell>
  );
}
