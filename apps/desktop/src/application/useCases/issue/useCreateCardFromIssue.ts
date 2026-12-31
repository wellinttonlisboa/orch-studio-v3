import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { refreshQueries } from "@/application/refreshQueries";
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
        refreshQueries(queryClient, ["board", projectId, board.kind]),
        refreshQueries(queryClient, ["boardProjection", projectId, board.kind]),
        refreshQueries(queryClient, ["worktree"]),
      ]),
  });
}
