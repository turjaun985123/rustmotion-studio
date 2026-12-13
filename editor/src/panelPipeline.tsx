// Pipeline panel (Domain G D06): job queue state, progress and
// bounded log view over packInspector.LogBuffer. Cancel/retry
// dispatch session commands; no job is faked locally.

import { useMemo, useState } from "react";
import { LogBuffer, type LogEntry } from "./packInspector";
import {
  DispatchButton,
  EmptyNote,
  Metrics,
  PanelShell,
  Progress,
  panelText,
  type PanelBaseProps,
} from "./panelShared";

export const PIPELINE_STRINGS = {
  en: {
    title: "Pipeline jobs",
    queued: "Queued",
    running: "Running",
    failed: "Failed",
    done: "Done",
    cancel: "Cancel job",
    retry: "Retry job",
    logFilter: "Filter log",
    log: "Job log",
    noJobs: "No pipeline jobs yet.",
  },
  bn: {
    title: "পাইপলাইন জব",
    queued: "সারিতে",
    running: "চলছে",
    failed: "ব্যর্থ",
    done: "সম্পন্ন",
    cancel: "জব বাতিল করুন",
    retry: "জব আবার চেষ্টা করুন",
    logFilter: "লগ ফিল্টার",
    log: "জব লগ",
    noJobs: "এখনো কোনো পাইপলাইন জব নেই।",
  },
} as const;

export type PipelineJobState = "queued" | "running" | "failed" | "done";
export interface PipelineJob {
  id: string;
  label: string;
  state: PipelineJobState;
  /** 0..1 */
  progress: number;
}

export interface PipelinePanelProps extends PanelBaseProps {
  jobs?: readonly PipelineJob[];
  log?: readonly LogEntry[];
}

export function PipelinePanel(props: PipelinePanelProps) {
  const t = panelText(props.lang, PIPELINE_STRINGS.en, PIPELINE_STRINGS.bn);
  const jobs = props.jobs ?? [];
  const [filter, setFilter] = useState("");
  const counts = useMemo(() => {
    const c: Record<PipelineJobState, number> = {
      queued: 0, running: 0, failed: 0, done: 0,
    };
    for (const job of jobs) c[job.state]++;
    return c;
  }, [jobs]);
  const logLines = useMemo(() => {
    const buffer = new LogBuffer(500);
    for (const entry of props.log ?? []) buffer.push(entry);
    return buffer.filter(new Set(["error", "warning", "info", "debug"]), filter);
  }, [props.log, filter]);
  return (
    <PanelShell id="pipeline" title={t("title")} lang={props.lang}>
      {jobs.length === 0 ? (
        <EmptyNote lang={props.lang} text={t("noJobs")} />
      ) : (
        <>
          <Metrics
            items={[
              [t("queued"), String(counts.queued)],
              [t("running"), String(counts.running)],
              [t("failed"), String(counts.failed)],
              [t("done"), String(counts.done)],
            ]}
          />
          <ul aria-label={t("title")}>
            {jobs.map((job) => (
              <li key={job.id}>
                {job.label} — {t(job.state)}{" "}
                <Progress label={job.label} fraction={job.progress} />{" "}
                {job.state === "running" || job.state === "queued" ? (
                  <DispatchButton
                    lang={props.lang}
                    command="pipeline_jobs_apply"
                    args={{ action: "cancel", jobId: job.id }}
                    onDispatch={props.onDispatch}
                    undoable={false}
                  >
                    {t("cancel")}
                  </DispatchButton>
                ) : null}
                {job.state === "failed" ? (
                  <DispatchButton
                    lang={props.lang}
                    command="pipeline_jobs_apply"
                    args={{ action: "retry", jobId: job.id }}
                    onDispatch={props.onDispatch}
                  >
                    {t("retry")}
                  </DispatchButton>
                ) : null}
              </li>
            ))}
          </ul>
        </>
      )}
      <label>
        {t("logFilter")}{" "}
        <input
          type="search"
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
      </label>
      <ol aria-label={t("log")}>
        {logLines.map((entry, i) => (
          <li key={`${entry.atMs}-${i}`}>
            [{entry.level}] {entry.text}
          </li>
        ))}
      </ol>
    </PanelShell>
  );
}
