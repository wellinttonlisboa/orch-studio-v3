import { useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { useGateways } from "@/application/gateways";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";
import { useCardRuns } from "@/application/useCases/cardOrchestration/useCardRuns";
import { useFollowedRun } from "@/application/useCases/cardOrchestration/useFollowedRun";
import type { AgentRunOutput, AgentRunSummary } from "@/domain/board/agentRun";

export type CardRunView = {
  running: boolean;
  /** Runs that ended, newest first. */
  runs: AgentRunSummary[];
  /** The run on screen: the one picked, the one happening, or the last one. */
  shownId: string | null;
  output: AgentRunOutput | null;
  loading: boolean;
  pick: (runId: string) => void;
};

/** The runs of a card and the one that is on screen. */
export function useCardRunView(projectId: string, cardId: string): CardRunView {
  const { cardOrchestration } = useGateways();
  const live = useCardLiveRun(projectId, cardId).data;
  const liveId = live?.status === "running" ? live.id : null;
  const runs = useCardRuns(projectId, cardId);
  const followed = useFollowedRun(projectId, cardId, liveId);
  const [picked, setPicked] = useState<string | null>(null);

  // A run that begins comes to the front.
  useEffect(() => {
    if (liveId) {
      setPicked(null);
    }
  }, [liveId]);

  const shownId = picked ?? liveId ?? followed?.run.id ?? runs.data?.[0]?.run.id ?? null;
  const isFollowed = shownId !== null && shownId === (liveId ?? followed?.run.id);
  const ended = useQuery({
    queryKey: ["cardOrchestration", "runOutput", projectId, cardId, shownId],
    enabled: shownId !== null && !isFollowed,
    // A run that ended does not change.
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: () => cardOrchestration.getRunOutput(projectId, cardId, shownId as string),
  });
  const shown = isFollowed ? followed : (ended.data ?? null);

  return {
    running: liveId !== null,
    runs: runs.data ?? [],
    shownId,
    output: shown?.run.id === shownId ? shown : null,
    loading: isFollowed ? followed?.run.id !== shownId : ended.isLoading,
    pick: setPicked,
  };
}
