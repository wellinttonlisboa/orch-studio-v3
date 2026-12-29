import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef } from "react";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";

/** When to look for the run of the next tasks, which the app begins by itself. */
const NEXT_RUN_MS = [1_000, 3_000, 8_000];

/** Reads the card, its questions, and its documents again when an agent run on it ends. */
export function useRefreshAfterRun(projectId: string, cardId: string) {
  const queryClient = useQueryClient();
  const running = useCardLiveRun(projectId, cardId).data?.status === "running";
  const wasRunning = useRef(false);

  useEffect(() => {
    if (wasRunning.current && !running) {
      void invalidateCardSituation(queryClient, projectId, cardId);
      for (const queryKey of [
        ["flow", "questions", projectId, cardId],
        ["card-artifact", projectId, cardId],
        ["spec-kit", "artifact", projectId, cardId],
        ["spec-kit", "artifacts", projectId, cardId],
        ["spec-kit", "tasks", projectId, cardId],
        ["spec-kit", "checks", projectId, cardId],
        ["cardReview", projectId, cardId],
      ]) {
        void queryClient.invalidateQueries({ queryKey });
      }
    }
    const ended = wasRunning.current && !running;
    wasRunning.current = running;
    if (!ended) {
      return;
    }
    const queryKey = ["cardOrchestration", "liveRun", projectId, cardId];
    const looks = NEXT_RUN_MS.map((wait) =>
      setTimeout(() => void queryClient.invalidateQueries({ queryKey }), wait),
    );
    return () => looks.forEach(clearTimeout);
  }, [running, projectId, cardId, queryClient]);
}
