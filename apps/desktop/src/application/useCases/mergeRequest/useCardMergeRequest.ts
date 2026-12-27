import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

/** The merge request that brings the branch of a card, or null. */
export function useCardMergeRequest(projectId: string, cardId: string, enabled: boolean) {
  const { mergeRequest } = useGateways();
  return useQuery({
    queryKey: mergeRequestQueryKeys.ofCard(projectId, cardId),
    queryFn: () => mergeRequest.getOfCard(projectId, cardId),
    // The server already took its time to answer, and a refusal stays the same.
    retry: false,
    enabled,
    staleTime: 60_000,
    refetchInterval: ({ state }) => (state.data?.pipeline === "running" ? 30_000 : false),
  });
}
