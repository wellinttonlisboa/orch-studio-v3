import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

/** What a card has that the server does not. Only this computer is asked. */
export function useCardChanges(projectId: string, cardId: string, enabled = true) {
  const { mergeRequest } = useGateways();
  return useQuery({
    queryKey: mergeRequestQueryKeys.changes(projectId, cardId),
    queryFn: () => mergeRequest.getChanges(projectId, cardId),
    enabled,
    retry: false,
    // The person may change files or make commits outside of the app.
    refetchOnWindowFocus: "always",
  });
}
