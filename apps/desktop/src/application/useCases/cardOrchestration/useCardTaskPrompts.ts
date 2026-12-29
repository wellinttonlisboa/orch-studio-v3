import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { taskPromptsQueryKey } from "@/application/useCases/cardOrchestration/taskPromptsQueryKey";

/** What the agent receives for each task of the card. */
export function useCardTaskPrompts(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: taskPromptsQueryKey(projectId, cardId),
    queryFn: () => cardOrchestration.listTaskPrompts(projectId, cardId),
  });
}
