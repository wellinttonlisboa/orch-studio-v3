import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { taskPromptsQueryKey } from "@/application/useCases/cardOrchestration/taskPromptsQueryKey";
import { specKitQueryKeys } from "@/application/useCases/specKit/specKitQueryKeys";

const TASKS_PATH = "tasks.md";

export function useToggleSpecKitTask(projectId: string, cardId: string) {
  const { specKit } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (lineIndex: number) => specKit.toggleTask(projectId, cardId, lineIndex),
    meta: { announceFailure: true },
    onSuccess: (result) => {
      void queryClient.invalidateQueries({ queryKey: taskPromptsQueryKey(projectId, cardId) });
      queryClient.setQueryData(
        specKitQueryKeys.artifact(projectId, cardId, TASKS_PATH, specKit.kind),
        (prev: { relativePath: string; content: string } | undefined) =>
          prev
            ? { ...prev, content: result.content }
            : { relativePath: TASKS_PATH, content: result.content },
      );
    },
  });
}
