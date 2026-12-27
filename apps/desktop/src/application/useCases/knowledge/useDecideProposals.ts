import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";
import type { ProposalDecision } from "@/domain/knowledge/memoryProposal";

export function useDecideProposals(projectId: string) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: async (decision: ProposalDecision) => {
      if (decision.type === "correct") {
        await knowledge.correctProposal(projectId, decision.id, decision.words);
        return;
      }
      for (const id of decision.ids) {
        await (decision.type === "keep"
          ? knowledge.keepProposal(projectId, id)
          : knowledge.discardProposal(projectId, id));
      }
    },
    onSettled: () =>
      Promise.all(
        [
          knowledgeQueryKeys.proposals(projectId),
          knowledgeQueryKeys.memories(projectId),
          knowledgeQueryKeys.searches(projectId),
        ].map((queryKey) => queryClient.invalidateQueries({ queryKey })),
      ),
  });
}
