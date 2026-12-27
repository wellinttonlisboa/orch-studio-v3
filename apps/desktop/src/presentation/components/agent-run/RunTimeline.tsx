import { Bot, CircleX, Clock3, FoldVertical, Square } from "lucide-react";
import { type ReactNode, useEffect, useMemo, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { AgentRunOutput } from "@/domain/agentRun/agentRun";
import { countActions, foldWork, runTimeline } from "@/domain/agentRun/agentRunTimeline";
import {
  type AnswerItem,
  TimelineEntries,
} from "@/presentation/components/agent-run/TimelineEntries";
import { TimelineRow } from "@/presentation/components/agent-run/TimelineRow";
import { Button } from "@/presentation/components/ui/button";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/presentation/components/ui/empty";
import { Notice } from "@/presentation/components/ui/notice";
import { useFormats } from "@/presentation/hooks/useFormats";

type RunTimelineProps = {
  output: AgentRunOutput | null;
  loading: boolean;
  cliName: string;
  /** Where the work remains and what comes next are not the same in both. */
  place?: "card" | "conversation";
  onShowRaw: () => void;
  answer?: AnswerItem;
  /** What to do after a run that went well. */
  nextStep?: ReactNode;
};

/** Work shorter than this is easier to read than to open. */
const FOLDED_FROM = 4;
/** How close to the end, in pixels, still counts as reading the end. */
const NEAR_END = 60;

/** What the agent says and does, as it happens and after it. */
export function RunTimeline({
  output,
  loading,
  cliName,
  place = "card",
  onShowRaw,
  answer,
  nextStep,
}: RunTimelineProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const end = useRef<HTMLDivElement>(null);
  const items = output?.items;
  const entries = useMemo(() => runTimeline(items ?? []), [items]);
  const status = output?.run.status;

  // Goes along with the agent, unless the person went back to read.
  // biome-ignore lint/correctness/useExhaustiveDependencies: each change of the entries moves the end
  useEffect(() => {
    const scroller = end.current?.closest("[data-run-scroll]");
    if (!scroller || status !== "running") {
      return;
    }
    const left = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight;
    const added = end.current?.previousElementSibling?.clientHeight ?? 0;
    if (left < NEAR_END + added) {
      scroller.scrollTop = scroller.scrollHeight;
    }
  }, [entries, status]);

  if (!output) {
    return loading ? (
      <p className="p-3 text-sm text-text-secondary">{t("state.loading")}</p>
    ) : (
      <Empty data-testid="run-empty">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Bot aria-hidden />
          </EmptyMedia>
          <EmptyTitle>{t("cardJourney.run.emptyTitle")}</EmptyTitle>
          <EmptyDescription>{t("cardJourney.run.emptyText")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    );
  }

  const { run } = output;
  const folded = foldWork(entries);
  const folds = status === "completed" && folded.work.length >= FOLDED_FROM;
  const took = (run.finishedAtUnixMs ?? run.startedAtUnixMs) - run.startedAtUnixMs;
  return (
    <div className="flex flex-col gap-[3px]" data-testid="run-timeline">
      {folds ? (
        <TimelineRow
          icon={FoldVertical}
          label={t("cardJourney.run.workedFor", { time: formats.duration(took) })}
          detail={t("cardJourney.run.actions", { count: countActions(output.items) })}
          state="completed"
        >
          <div className="-ml-[45px] flex flex-col gap-[3px]">
            <TimelineEntries entries={folded.work} />
          </div>
        </TimelineRow>
      ) : null}
      <TimelineEntries entries={folds ? folded.answer : entries} answer={answer} />
      {status === "running" && entries.length === 0 ? (
        <p className="px-2.5 py-2 text-sm text-text-secondary">{t("cardJourney.run.starting")}</p>
      ) : null}
      {status === "running" && !run.takesAnswers ? (
        <p className="px-2.5 py-2 text-[13px] text-text-secondary" data-testid="run-no-answers">
          {t("cardJourney.run.noAnswers", { cli: cliName })}
        </p>
      ) : null}
      <RunEnd output={output} cliName={cliName} place={place} onShowRaw={onShowRaw} />
      {status === "completed" ? nextStep : null}
      <div ref={end} />
    </div>
  );
}

function RunEnd({
  output,
  cliName,
  place,
  onShowRaw,
}: Pick<RunTimelineProps, "cliName" | "place" | "onShowRaw"> & { output: AgentRunOutput }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { limit, failure, run } = output;
  if (limit && run.status !== "completed") {
    const resets = limit.resetsAtUnixMs;
    return (
      <Notice
        icon={Clock3}
        tone="you"
        className="mt-2"
        role="status"
        data-testid="run-limit"
        title={t("cardJourney.run.limitTitle", { cli: cliName })}
      >
        {resets ? t("cardJourney.run.limitResets", { time: formats.dateTime(resets) }) : null}{" "}
        {t(place === "card" ? "cardJourney.run.limitText" : "sessions.run.limitText")}
      </Notice>
    );
  }
  if (run.status === "failed") {
    return (
      <Notice
        icon={CircleX}
        tone="error"
        className="mt-2"
        role="alert"
        data-testid="run-failed"
        title={t("cardJourney.run.failedTitle")}
        actions={
          <Button size="sm" variant="ghost" onClick={onShowRaw}>
            {t("cardJourney.run.showRaw")}
          </Button>
        }
      >
        {failure
          ? t([`errors.${failure.code}`, "errors.unexpected"], { subject: failure.subject })
          : null}
      </Notice>
    );
  }
  return run.status === "stopped" ? (
    <Notice
      icon={Square}
      className="mt-2"
      role="status"
      data-testid="run-stopped"
      title={t(place === "card" ? "cardJourney.run.stoppedTitle" : "sessions.run.stoppedTitle")}
    >
      {t(place === "card" ? "cardJourney.run.stoppedText" : "sessions.run.stoppedText")}
    </Notice>
  ) : null;
}
