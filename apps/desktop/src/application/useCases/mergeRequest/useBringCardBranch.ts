import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

/** Joins what somebody sent to the branch of the card with what is here. */
export function useBringCardBranch(projectId: string, cardId: string) {
  const { mergeRequest } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => mergeRequest.bringBranch(projectId, cardId),
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: mergeRequestQueryKeys.project(projectId) }),
  });
}
