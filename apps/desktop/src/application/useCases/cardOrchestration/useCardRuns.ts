import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Runs of a card that ended, newest first. */
export function useCardRuns(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: ["cardOrchestration", "runs", projectId, cardId, cardOrchestration.kind],
    queryFn: () => cardOrchestration.listRuns(projectId, cardId),
  });
}
