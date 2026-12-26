import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCardReconcile(projectId: string | null, cardId: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: ["cardOrchestration", "reconcile", projectId, cardId, cardOrchestration.kind],
    enabled: Boolean(projectId && cardId),
    queryFn: () => cardOrchestration.reconcileCard(projectId as string, cardId),
  });
}
