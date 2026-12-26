import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";

export function useCardReviewReport(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: cardReviewQueryKey(projectId, cardId),
    queryFn: () => cardOrchestration.getReviewReport(projectId, cardId),
  });
}
