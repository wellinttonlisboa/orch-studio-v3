import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { cardChecksQueryKey } from "@/application/useCases/cardOrchestration/cardChecksQueryKey";

/** What the checks of a card found. */
export function useCardChecks(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: cardChecksQueryKey(projectId, cardId),
    queryFn: () => cardOrchestration.getChecks(projectId, cardId),
  });
}
