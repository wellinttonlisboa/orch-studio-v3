import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";
import { useStartCardRun } from "@/application/useCases/cardOrchestration/useStartCardRun";
import { useStopCardRun } from "@/application/useCases/cardOrchestration/useStopCardRun";
import { useSubscribeCardRunEvents } from "@/application/useCases/cardOrchestration/useSubscribeCardRunEvents";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { AgentRunEvent, AgentRunSnapshot } from "@/domain/board/agentRun";
import { Button } from "@/presentation/components/ui/button";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

type LiveExecutionPanelProps = {
  projectId: string;
  cardId: string;
};

export function LiveExecutionPanel({ projectId, cardId }: LiveExecutionPanelProps) {
  const { t } = useTranslation();
  const subscribeRunEvents = useSubscribeCardRunEvents();
  const liveRun = useCardLiveRun(projectId, cardId);
  const startRun = useStartCardRun(projectId, cardId);
  const stopRun = useStopCardRun(projectId, cardId);
  const agentsQuery = useDetectedAgents();
  const [providerSlug, setProviderSlug] = useState("");
  const [transcript, setTranscript] = useState("");

  const agents = agentsQuery.data?.agents ?? [];
  const installedAgents = agents.filter((agent) => agent.installed);
  const selectedProvider = providerSlug || installedAgents[0]?.kind || "";

  const liveRunId = liveRun.data?.id;
  const liveRunStatus = liveRun.data?.status;

  useEffect(() => {
    if (liveRunStatus !== "running" || !liveRunId) {
      return;
    }
    const unsubscribe = subscribeRunEvents(projectId, cardId, liveRunId, (event: AgentRunEvent) => {
      if (event.kind === "output_chunk") {
        setTranscript((prev) => prev + event.text);
      }
      if (event.kind === "failed") {
        setTranscript((prev) => `${prev}\n${event.message}`);
      }
    });
    return unsubscribe;
  }, [cardId, liveRunId, liveRunStatus, projectId, subscribeRunEvents]);

  const metricsLine = useMemo(() => {
    const run = liveRun.data;
    if (!run) {
      return t("cardJourney.live.noRun");
    }
    const statusLabels: Record<AgentRunSnapshot["status"], string> = {
      idle: t("cardJourney.live.status.idle"),
      running: t("cardJourney.live.status.running"),
      completed: t("cardJourney.live.status.completed"),
      failed: t("cardJourney.live.status.failed"),
      stopped: t("cardJourney.live.status.stopped"),
    };
    return t("cardJourney.live.metrics", {
      status: statusLabels[run.status],
      input: run.inputTokens,
      output: run.outputTokens,
      cost: run.estimatedCostUsd.toFixed(2),
      task: run.currentTask || t("cardJourney.live.taskEmpty"),
    });
  }, [liveRun.data, t]);

  const running = liveRun.data?.status === "running";

  return (
    <section className="space-y-3" data-testid="live-execution-panel">
      <p className="text-sm text-text-secondary">{metricsLine}</p>
      <div className="flex flex-wrap items-end gap-2">
        <div className="min-w-[10rem] flex-1">
          <span className="text-xs text-text-secondary">{t("cardJourney.live.provider")}</span>
          <Select value={selectedProvider} onValueChange={setProviderSlug}>
            <SelectTrigger size="sm" aria-label={t("cardJourney.live.provider")}>
              <SelectValue placeholder={t("cardJourney.live.providerPlaceholder")} />
            </SelectTrigger>
            <SelectContent>
              {installedAgents.map((agent) => (
                <SelectItem key={agent.kind} value={agent.kind}>
                  {agent.displayName}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <Button
          data-testid="live-run-start"
          disabled={!selectedProvider || running || startRun.isPending}
          onClick={() =>
            void startRun.mutateAsync({
              providerSlug: selectedProvider,
            })
          }
        >
          {t("cardJourney.live.start")}
        </Button>
        <Button
          data-testid="live-run-stop"
          variant="destructive"
          disabled={!running || stopRun.isPending}
          onClick={() => void stopRun.mutateAsync()}
        >
          {t("cardJourney.live.stop")}
        </Button>
      </div>
      <ScrollArea className="h-48 rounded-md border border-border bg-muted/30 p-3">
        <pre
          className="whitespace-pre-wrap font-mono text-xs text-foreground"
          data-testid="live-run-transcript"
        >
          {transcript || t("cardJourney.live.transcriptEmpty")}
        </pre>
      </ScrollArea>
    </section>
  );
}
