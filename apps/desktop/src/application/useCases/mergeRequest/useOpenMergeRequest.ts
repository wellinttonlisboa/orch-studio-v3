import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";
import type { NewMergeRequest } from "@/domain/mergeRequest/mergeRequest";

/** Sends the branch of a card and opens its merge request. Who asks shows why it fails. */
export function useOpenMergeRequest(projectId: string, cardId: string) {
  const { mergeRequest } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (own: NewMergeRequest) => mergeRequest.openOfCard(projectId, cardId, own),
    // Also when it fails: the branch may have been sent.
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: mergeRequestQueryKeys.project(projectId) }),
  });
}
