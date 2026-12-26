import { useCallback } from "react";
import { useGateways } from "@/application/gateways";
import type { AgentRunEvent } from "@/domain/board/agentRun";

export function useSubscribeCardRunEvents() {
  const { cardOrchestration } = useGateways();
  return useCallback(
    (projectId: string, cardId: string, runId: string, onEvent: (event: AgentRunEvent) => void) =>
      cardOrchestration.subscribeRunEvents(projectId, cardId, runId, onEvent),
    [cardOrchestration],
  );
}
