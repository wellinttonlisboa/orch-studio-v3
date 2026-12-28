import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

/** What agents looked for and nobody wrote. */
export function useUnansweredSearches(projectId: string) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.unanswered(projectId), knowledge.kind],
    queryFn: () => knowledge.listUnanswered(projectId),
  });
}

/** Takes one off the list, by its text. */
export function useForgetUnanswered(projectId: string) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (text: string) => knowledge.forgetUnanswered(projectId, text),
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.unanswered(projectId) }),
  });
}
