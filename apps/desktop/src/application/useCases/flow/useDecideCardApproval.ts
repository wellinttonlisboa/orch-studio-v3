import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";

type Decided = { approvalId: string; decision: "approve" | "deny" };

/** Says yes or no to something that a card asked for. */
export function useDecideCardApproval(projectId: string, cardId: string) {
  const { flow } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ approvalId, decision }: Decided) =>
      flow.decideApproval(projectId, approvalId, decision),
    onSuccess: async () => {
      await invalidateCardSituation(client, projectId, cardId);
      await client.invalidateQueries({ queryKey: ["flow", "approvals", projectId] });
    },
  });
}
