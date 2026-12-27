import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";

/** The issue that a card came from, and what changed in it. */
export function useCardIssue(projectId: string, cardId: string) {
  const { issue } = useGateways();
  return useQuery({
    queryKey: issueQueryKeys.ofCard(projectId, cardId),
    queryFn: () => issue.getCardIssue(projectId, cardId),
    // The tracker already took its time to answer, and a refusal stays the same.
    retry: false,
    staleTime: 60_000,
  });
}
