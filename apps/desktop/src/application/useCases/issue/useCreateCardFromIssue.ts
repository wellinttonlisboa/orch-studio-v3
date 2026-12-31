import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";

/** Turns an issue into a card, and gives its id. */
export function useCreateCardFromIssue(projectId: string) {
  const { issue, board, settings } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: async (number: number) => {
      const { developerHandle } = await settings.getAppSettings();
      return issue.createCard(projectId, number, developerHandle ?? null);
    },
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: issueQueryKeys.project(projectId) }),
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["boardProjection", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["worktree"] }),
      ]),
  });
}
