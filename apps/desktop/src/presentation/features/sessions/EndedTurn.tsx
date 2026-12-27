import { FoldVertical } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useRunOutput } from "@/application/useCases/agentRun/useRunOutput";
import type { AgentRunSummary } from "@/domain/agentRun/agentRun";
import { foldWork, runTimeline } from "@/domain/agentRun/agentRunTimeline";
import type { SessionTurn } from "@/domain/agentSession/agentSession";
import { AgentAnswer } from "@/presentation/components/agent-run/AgentAnswer";
import type { GoOn } from "@/presentation/components/agent-run/RunLimit";
import { RunTimeline } from "@/presentation/components/agent-run/RunTimeline";
import { TimelineEntries } from "@/presentation/components/agent-run/TimelineEntries";
import { TimelineRow } from "@/presentation/components/agent-run/TimelineRow";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

type EndedTurnProps = {
  projectId: string;
  turn: SessionTurn;
  /** Its run, when it is still kept. */
  run: AgentRunSummary | null;
  loading: boolean;
  onShowRaw: () => void;
  goOn?: GoOn;
};

/** An answer from before: its work is one line that opens. */
export function EndedTurn({ projectId, turn, run, loading, onShowRaw, goOn }: EndedTurnProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  if (turn.answer === null) {
    return run ? (
      <UnansweredTurn projectId={projectId} runId={run.run.id} onShowRaw={onShowRaw} goOn={goOn} />
    ) : (
      <p className="px-2.5 text-[13px] text-text-secondary">
        {t(loading ? "state.loading" : "sessions.unanswered")}
      </p>
    );
  }
  return (
    <div className="flex flex-col gap-2">
      {run && run.actions > 0 ? (
        <TimelineRow
          icon={FoldVertical}
          label={t("cardJourney.run.workedFor", {
            time: formats.duration((run.run.finishedAtUnixMs ?? 0) - run.run.startedAtUnixMs),
          })}
          detail={t("cardJourney.run.actions", { count: run.actions })}
          state="completed"
        >
          <TurnWork projectId={projectId} runId={run.run.id} />
        </TimelineRow>
      ) : null}
      <AgentAnswer text={turn.answer} />
    </div>
  );
}

/** Read only when the person opens it. */
function TurnWork({ projectId, runId }: { projectId: string; runId: string }) {
  const { t } = useTranslation();
  const { data, isLoading } = useRunOutput(projectId, runId);
  if (!data) {
    return (
      <p className="text-[13px] text-text-secondary">
        {t(isLoading ? "state.loading" : "sessions.workUnread")}
      </p>
    );
  }
  return (
    <div className="-ml-[45px] flex flex-col gap-[3px]">
      <TimelineEntries entries={foldWork(runTimeline(data.items)).work} />
    </div>
  );
}

/** Work that failed or was stopped: all that there is of it. */
function UnansweredTurn({
  projectId,
  runId,
  onShowRaw,
  goOn,
}: Pick<EndedTurnProps, "projectId" | "onShowRaw" | "goOn"> & { runId: string }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { data, isLoading } = useRunOutput(projectId, runId);
  if (!data && !isLoading) {
    return <p className="px-2.5 text-[13px] text-text-secondary">{t("sessions.workUnread")}</p>;
  }
  return (
    <RunTimeline
      output={data ?? null}
      loading={isLoading}
      place="conversation"
      cliName={cliName(data?.run.providerSlug ?? "")}
      onShowRaw={onShowRaw}
      goOn={goOn}
    />
  );
}
