// Render panel (Domain C D06): material/render graph validation
// and topological order over packInspector graph logic, plus the
// downstream recompile set for a changed node. Applying a graph
// edit dispatches a session command.

import { useMemo } from "react";
import {
  downstreamNodes,
  topoSortGraph,
  validateGraph,
  type GraphEdge,
  type GraphNode,
} from "./packInspector";
import {
  DispatchButton,
  EmptyNote,
  IssueList,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const RENDER_STRINGS = {
  en: {
    title: "Render graph",
    nodes: "Nodes",
    edges: "Edges",
    order: "Evaluation order",
    cyclic: "cycle — no valid order",
    graphIssues: "Graph issues",
    recompile: "Recompile after change",
    applyGraph: "Apply graph",
    noGraph: "No render graph loaded.",
  },
  bn: {
    title: "রেন্ডার গ্রাফ",
    nodes: "নোড",
    edges: "এজ",
    order: "মূল্যায়নের ক্রম",
    cyclic: "চক্র — বৈধ ক্রম নেই",
    graphIssues: "গ্রাফ সমস্যা",
    recompile: "পরিবর্তনের পর পুনঃকম্পাইল",
    applyGraph: "গ্রাফ প্রয়োগ করুন",
    noGraph: "কোনো রেন্ডার গ্রাফ লোড হয়নি।",
  },
} as const;

export interface RenderPanelProps extends PanelBaseProps {
  nodes?: readonly GraphNode[];
  edges?: readonly GraphEdge[];
  changedNodeId?: string;
}

export function RenderPanel(props: RenderPanelProps) {
  const t = panelText(props.lang, RENDER_STRINGS.en, RENDER_STRINGS.bn);
  const nodes = props.nodes ?? [];
  const edges = props.edges ?? [];
  const issues = useMemo(() => validateGraph(nodes, edges), [nodes, edges]);
  const order = useMemo(() => topoSortGraph(nodes, edges), [nodes, edges]);
  const recompile = props.changedNodeId
    ? [...downstreamNodes(edges, props.changedNodeId)].sort()
    : [];
  return (
    <PanelShell id="render" title={t("title")} lang={props.lang}>
      {nodes.length === 0 ? (
        <EmptyNote lang={props.lang} text={t("noGraph")} />
      ) : (
        <>
          <Metrics
            items={[
              [t("nodes"), String(nodes.length)],
              [t("edges"), String(edges.length)],
              [t("order"), order ? order.join(" → ") : t("cyclic")],
              ...(props.changedNodeId
                ? [[t("recompile"), recompile.join(", ") || "—"] as const]
                : []),
            ]}
          />
          <ul aria-label={t("nodes")}>
            {nodes.map((node) => (
              <li key={node.id}>
                {node.id} <small>({node.kind})</small>
              </li>
            ))}
          </ul>
        </>
      )}
      <IssueList lang={props.lang} issues={issues} label={t("graphIssues")} />
      <DispatchButton
        lang={props.lang}
        command="render_graph_apply"
        args={{ nodeCount: nodes.length, edgeCount: edges.length }}
        onDispatch={props.onDispatch}
      >
        {t("applyGraph")}
      </DispatchButton>
    </PanelShell>
  );
}
