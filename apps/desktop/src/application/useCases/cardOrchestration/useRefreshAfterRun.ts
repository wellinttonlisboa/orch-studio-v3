import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef } from "react";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";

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
    wasRunning.current = running;
  }, [running, projectId, cardId, queryClient]);
}
