import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

/** What changed in a file that is in no commit. */
export function useCardChange(projectId: string, cardId: string, path: string) {
  const { mergeRequest } = useGateways();
  return useQuery({
    queryKey: mergeRequestQueryKeys.change(projectId, cardId, path),
    queryFn: () => mergeRequest.readChange(projectId, cardId, path),
    retry: false,
  });
}
