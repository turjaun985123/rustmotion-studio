// Rig panel (Domain D D06): bone tree with depth, rig
// validation and skin-weight normalization preview over
// packInspector rig logic. Pose/weight edits dispatch session
// commands; weight painting itself stays in the viewport.

import { useMemo } from "react";
import {
  boneDepth,
  normalizeWeights,
  validateRig,
  type Bone,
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

export const RIG_STRINGS = {
  en: {
    title: "Rig",
    bones: "Bones",
    roots: "Root bones",
    rigIssues: "Rig issues",
    weights: "Normalized skin weights",
    applyPose: "Apply pose",
    noRig: "No rig loaded.",
  },
  bn: {
    title: "রিগ",
    bones: "হাড়",
    roots: "মূল হাড়",
    rigIssues: "রিগ সমস্যা",
    weights: "স্বাভাবিক করা স্কিন ওজন",
    applyPose: "পোজ প্রয়োগ করুন",
    noRig: "কোনো রিগ লোড হয়নি।",
  },
} as const;

export interface RigPanelProps extends PanelBaseProps {
  bones?: readonly Bone[];
  weights?: Readonly<Record<string, number>>;
  maxInfluences?: number;
}

export function RigPanel(props: RigPanelProps) {
  const t = panelText(props.lang, RIG_STRINGS.en, RIG_STRINGS.bn);
  const bones = props.bones ?? [];
  const issues = useMemo(() => validateRig(bones), [bones]);
  const normalized = useMemo(
    () => normalizeWeights(props.weights ?? {}, props.maxInfluences ?? 4),
    [props.weights, props.maxInfluences],
  );
  const weightEntries = Object.entries(normalized).sort((a, b) => b[1] - a[1]);
  return (
    <PanelShell id="rig" title={t("title")} lang={props.lang}>
      {bones.length === 0 ? (
        <EmptyNote lang={props.lang} text={t("noRig")} />
      ) : (
        <>
          <Metrics
            items={[
              [t("bones"), String(bones.length)],
              [
                t("roots"),
                String(bones.filter((b) => b.parentId === null).length),
              ],
            ]}
          />
          <ul aria-label={t("bones")}>
            {bones.map((bone) => (
              <li
                key={bone.id}
                style={{ marginInlineStart: boneDepth(bones, bone.id) * 16 }}
              >
                {bone.name} <small>({bone.length})</small>
              </li>
            ))}
          </ul>
        </>
      )}
      <IssueList lang={props.lang} issues={issues} label={t("rigIssues")} />
      {weightEntries.length > 0 ? (
        <>
          <p>{t("weights")}</p>
          <ul aria-label={t("weights")}>
            {weightEntries.map(([id, weight]) => (
              <li key={id}>
                {id}: {weight.toFixed(3)}
              </li>
            ))}
          </ul>
        </>
      ) : null}
      <DispatchButton
        lang={props.lang}
        command="rig_editor_apply"
        args={{ boneCount: bones.length }}
        onDispatch={props.onDispatch}
      >
        {t("applyPose")}
      </DispatchButton>
    </PanelShell>
  );
}
