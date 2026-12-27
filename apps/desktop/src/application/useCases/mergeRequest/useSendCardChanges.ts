import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";
import type { CardChangesToSend } from "@/domain/mergeRequest/cardChanges";

/** Makes a commit, sends the branch of the card, or both. Who asks shows why it fails. */
export function useSendCardChanges(projectId: string, cardId: string) {
  const { mergeRequest } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (own: CardChangesToSend) => mergeRequest.sendChanges(projectId, cardId, own),
    // Also when it fails: the commit may have been made.
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: mergeRequestQueryKeys.project(projectId) }),
  });
}
