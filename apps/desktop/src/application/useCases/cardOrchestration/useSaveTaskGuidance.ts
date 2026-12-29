import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { taskPromptsQueryKey } from "@/application/useCases/cardOrchestration/taskPromptsQueryKey";

/** Keeps what the agent should have in mind in one task. */
export function useSaveTaskGuidance(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ taskId, text }: { taskId: string; text: string }) =>
      cardOrchestration.saveTaskGuidance(projectId, cardId, taskId, text),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: taskPromptsQueryKey(projectId, cardId) }),
  });
}
