// Agent panel (Domain A D06): command discoverability, ranked
// palette preview and macro validation over packCommands logic.
// Approving/running an agent action dispatches a session command;
// the panel itself never executes anything.

import { useMemo, useState } from "react";
import {
  discoverabilityAudit,
  rankCommands,
  validateMacro,
  type Command,
  type Macro,
} from "./packCommands";
import {
  DispatchButton,
  EmptyNote,
  IssueList,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const AGENT_STRINGS = {
  en: {
    title: "Agent studio",
    search: "Search commands",
    commands: "Commands",
    withShortcut: "With shortcut",
    withKeywords: "With keywords",
    undiscoverable: "Undiscoverable",
    macroIssues: "Macro issues",
    approve: "Approve agent plan",
    noCommands: "No commands registered for the agent yet.",
  },
  bn: {
    title: "এজেন্ট স্টুডিও",
    search: "কমান্ড খুঁজুন",
    commands: "কমান্ড",
    withShortcut: "শর্টকাটসহ",
    withKeywords: "কীওয়ার্ডসহ",
    undiscoverable: "খুঁজে পাওয়া যায় না",
    macroIssues: "ম্যাক্রো সমস্যা",
    approve: "এজেন্ট পরিকল্পনা অনুমোদন করুন",
    noCommands: "এজেন্টের জন্য এখনো কোনো কমান্ড নিবন্ধিত নেই।",
  },
} as const;

export interface AgentPanelProps extends PanelBaseProps {
  commands?: readonly Command[];
  macro?: Macro;
  favorites?: ReadonlySet<string>;
  recents?: readonly string[];
  context?: string | null;
}

export function AgentPanel(props: AgentPanelProps) {
  const t = panelText(props.lang, AGENT_STRINGS.en, AGENT_STRINGS.bn);
  const commands = props.commands ?? [];
  const [query, setQuery] = useState("");
  const audit = useMemo(() => discoverabilityAudit(commands), [commands]);
  const ranked = useMemo(
    () =>
      rankCommands(commands, query, {
        recents: props.recents ?? [],
        favorites: props.favorites ?? new Set(),
        usage: {},
        context: props.context ?? null,
      }),
    [commands, query, props.recents, props.favorites, props.context],
  );
  const macroIssues = props.macro
    ? validateMacro(props.macro, new Set(commands.map((c) => c.id)))
    : [];
  return (
    <PanelShell id="agent" title={t("title")} lang={props.lang}>
      {commands.length === 0 ? (
        <EmptyNote lang={props.lang} text={t("noCommands")} />
      ) : (
        <>
          <Metrics
            items={[
              [t("commands"), String(audit.total)],
              [t("withShortcut"), String(audit.withShortcut)],
              [t("withKeywords"), String(audit.withKeywords)],
              [t("undiscoverable"), audit.undiscoverable.join(", ") || "—"],
            ]}
          />
          <label>
            {t("search")}{" "}
            <input
              type="search"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
          </label>
          <ul aria-label={t("commands")}>
            {ranked.map((cmd) => (
              <li key={cmd.id}>
                {cmd.title} <small>({cmd.category})</small>
                {cmd.shortcut ? <kbd> {cmd.shortcut}</kbd> : null}
                {cmd.destructive ? <strong> !</strong> : null}
              </li>
            ))}
          </ul>
        </>
      )}
      {props.macro ? (
        <IssueList lang={props.lang} issues={macroIssues} label={t("macroIssues")} />
      ) : null}
      <DispatchButton
        lang={props.lang}
        command="agent_studio_apply"
        args={{ macroId: props.macro?.id ?? null }}
        onDispatch={props.onDispatch}
      >
        {t("approve")}
      </DispatchButton>
    </PanelShell>
  );
}
