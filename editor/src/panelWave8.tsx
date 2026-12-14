// Adoption Wave 8 D06: one labelled editor panel
// section per remaining workstream (22 cells, see
// docs/mega/adopt-shared-wave8.md). Sections are
// read-only subject summaries: the integrator mounts
// <Wave8Panel> in the App pack-panels dock (exact
// wiring in the doc) and may pass measured subject
// summaries keyed by workstream label; without them
// each section renders its empty note, never invented
// numbers. EN/BN chrome via panelShared; the
// screen-reader verdict stays the user's.

import {
  EmptyNote,
  Metrics,
  PanelShell,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const WAVE8_STRINGS = {
  en: {
    title: "Wave 8 surfaces",
    kind: "Kind",
    units: "Units",
    digest: "Digest",
    noSubject: "No measured subject summary connected yet.",
  },
  bn: {
    title: "ওয়েভ ৮ সারফেস",
    kind: "ধরন",
    units: "একক",
    digest: "ডাইজেস্ট",
    noSubject: "এখনো কোনো মাপা বিষয় সারাংশ যুক্ত হয়নি।",
  },
} as const;

export interface Wave8PanelRow {
  rm: string;
  ws: string;
  id: string;
  titleEn: string;
  titleBn: string;
  topic: string;
}

// Mirrored verbatim from PANELS in
// crates/rm-session/src/adopt_shared_wave8.rs; the
// Rust test asserts both sides carry every id, RM id
// and EN title.
export const WAVE8_PANELS: readonly Wave8PanelRow[] = [
  { rm: "RM-4156", ws: "C04", id: "wave8-c04", titleEn: "C04 Look", titleBn: "C04 লুক", topic: "material look" },
  { rm: "RM-4206", ws: "C05", id: "wave8-c05", titleEn: "C05 Asset search", titleBn: "C05 সম্পদ খোঁজ", topic: "asset search" },
  { rm: "RM-4456", ws: "C10", id: "wave8-c10", titleEn: "C10 Objects", titleBn: "C10 বস্তু", topic: "scene objects" },
  { rm: "RM-4656", ws: "C14", id: "wave8-c14", titleEn: "C14 Finishing", titleBn: "C14 ফিনিশিং", topic: "finishing" },
  { rm: "RM-4706", ws: "C15", id: "wave8-c15", titleEn: "C15 Environment", titleBn: "C15 পরিবেশ", topic: "environment" },
  { rm: "RM-4806", ws: "C17", id: "wave8-c17", titleEn: "C17 Simulation", titleBn: "C17 সিমুলেশন", topic: "simulation" },
  { rm: "RM-5156", ws: "D04", id: "wave8-d04", titleEn: "D04 Auto-rigging", titleBn: "D04 অটো-রিগিং", topic: "auto-rig fit" },
  { rm: "RM-5856", ws: "D18", id: "wave8-d18", titleEn: "D18 Sim quality", titleBn: "D18 সিম মান", topic: "simulation quality" },
  { rm: "RM-5906", ws: "D19", id: "wave8-d19", titleEn: "D19 Export", titleBn: "D19 রপ্তানি", topic: "animation export" },
  { rm: "RM-5956", ws: "D20", id: "wave8-d20", titleEn: "D20 Validation", titleBn: "D20 যাচাই", topic: "character validation" },
  { rm: "RM-8306", ws: "G07", id: "wave8-g07", titleEn: "G07 Pipeline", titleBn: "G07 পাইপলাইন", topic: "pipeline running" },
  { rm: "RM-8456", ws: "G10", id: "wave8-g10", titleEn: "G10 Perf budget", titleBn: "G10 পারফ বাজেট", topic: "performance budget" },
  { rm: "RM-8506", ws: "G11", id: "wave8-g11", titleEn: "G11 Capabilities", titleBn: "G11 সক্ষমতা", topic: "security capabilities" },
  { rm: "RM-8656", ws: "G14", id: "wave8-g14", titleEn: "G14 Recovery", titleBn: "G14 পুনরুদ্ধার", topic: "recovery" },
  { rm: "RM-9056", ws: "H02", id: "wave8-h02", titleEn: "H02 Plugins", titleBn: "H02 প্লাগইন", topic: "plugins" },
  { rm: "RM-9156", ws: "H04", id: "wave8-h04", titleEn: "H04 Cheatsheet", titleBn: "H04 চিটশিট", topic: "cockpit cheatsheet" },
  { rm: "RM-9506", ws: "H11", id: "wave8-h11", titleEn: "H11 Trust checklist", titleBn: "H11 আস্থা তালিকা", topic: "trust checklist" },
  { rm: "RM-9656", ws: "H14", id: "wave8-h14", titleEn: "H14 Relink", titleBn: "H14 রিলিংক", topic: "asset relink" },
  { rm: "RM-9706", ws: "H15", id: "wave8-h15", titleEn: "H15 Onboarding", titleBn: "H15 অনবোর্ডিং", topic: "onboarding" },
  { rm: "RM-9856", ws: "H18", id: "wave8-h18", titleEn: "H18 Proof errors", titleBn: "H18 প্রমাণ ত্রুটি", topic: "proof errors" },
  { rm: "RM-9906", ws: "H19", id: "wave8-h19", titleEn: "H19 Perf samples", titleBn: "H19 পারফ নমুনা", topic: "metrics samples" },
  { rm: "RM-9956", ws: "H20", id: "wave8-h20", titleEn: "H20 Research", titleBn: "H20 গবেষণা", topic: "long-horizon research" },
];

export interface Wave8SubjectSummary {
  kind: string;
  units: number;
  digest: string;
}

export interface Wave8PanelProps extends PanelBaseProps {
  subjects?: Readonly<Record<string, Wave8SubjectSummary>>;
}

export function Wave8Panel(props: Wave8PanelProps) {
  const t = panelText(props.lang, WAVE8_STRINGS.en, WAVE8_STRINGS.bn);
  return (
    <PanelShell id="wave8" title={t("title")} lang={props.lang}>
      {WAVE8_PANELS.map((row) => {
        const title = props.lang === "bn" ? row.titleBn : row.titleEn;
        const subject = props.subjects?.[row.ws];
        return (
          <section
            key={row.id}
            className="panel-body"
            data-testid={`panel-${row.id}`}
            data-rm={row.rm}
            aria-label={title}
            lang={props.lang === "bn" ? "bn" : "en"}
          >
            <h4>{title}</h4>
            <p className="muted">
              {row.ws} · {row.rm} · {row.topic}
            </p>
            {subject ? (
              <Metrics
                items={[
                  [t("kind"), subject.kind],
                  [t("units"), String(subject.units)],
                  [t("digest"), subject.digest],
                ]}
              />
            ) : (
              <EmptyNote lang={props.lang} text={t("noSubject")} />
            )}
          </section>
        );
      })}
    </PanelShell>
  );
}
