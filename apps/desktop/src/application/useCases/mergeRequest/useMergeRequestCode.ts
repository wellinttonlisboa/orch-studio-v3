import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

/** What a merge request changes, and what was said about it. */
export function useMergeRequestCode(projectId: string, number: number) {
  const { mergeRequest } = useGateways();
  return useQuery({
    queryKey: mergeRequestQueryKeys.code(projectId, number),
    queryFn: () => mergeRequest.readCode(projectId, number),
    // The server already took its time to answer, and a refusal stays the same.
    retry: false,
    staleTime: 60_000,
  });
}
