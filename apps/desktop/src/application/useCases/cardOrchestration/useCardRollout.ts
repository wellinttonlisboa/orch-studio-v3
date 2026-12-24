import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { cardRolloutQueryKey } from "@/application/useCases/cardOrchestration/cardRolloutQueryKey";

export function useCardRollout(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: cardRolloutQueryKey(projectId, cardId, cardOrchestration.kind),
    queryFn: () => cardOrchestration.getRollout(projectId, cardId),
  });
}
