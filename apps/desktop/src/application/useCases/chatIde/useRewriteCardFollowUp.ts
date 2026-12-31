import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Changes the words of a follow-up that still waits. */
export function useRewriteCardFollowUp(projectId: string, cardId: string) {
  const { cardFollowUp } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ id, content }: { id: string; content: string }) =>
      cardFollowUp.rewrite(projectId, cardId, id, content),
    onSettled: () => client.invalidateQueries({ queryKey: ["cardFollowUps", projectId, cardId] }),
  });
}
