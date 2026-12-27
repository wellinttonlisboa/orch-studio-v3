import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";

/** The card takes the text that the issue has now, or stays as it is. */
export function useDecideIssueChange(projectId: string, cardId: string) {
  const { issue, board } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (take: boolean) => issue.decideChange(projectId, cardId, take),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: issueQueryKeys.ofCard(projectId, cardId) }),
        queryClient.invalidateQueries({ queryKey: ["cardJourney", projectId, cardId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["boardProjection", projectId, board.kind] }),
      ]),
  });
}
