import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

/** What would go in the merge request of a card now. */
export function useMergeRequestPlan(projectId: string, cardId: string) {
  const { mergeRequest } = useGateways();
  return useQuery({
    queryKey: mergeRequestQueryKeys.plan(projectId, cardId),
    queryFn: () => mergeRequest.planOfCard(projectId, cardId),
    // The server already took its time to answer, and a refusal stays the same.
    retry: false,
    // The agent or the person may have made a commit meanwhile.
    gcTime: 0,
  });
}
