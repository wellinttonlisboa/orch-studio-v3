import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

/** A whole merge request. While its pipeline works, it is read again. */
export function useMergeRequest(projectId: string, number: number) {
  const { mergeRequest } = useGateways();
  return useQuery({
    queryKey: mergeRequestQueryKeys.one(projectId, number),
    queryFn: () => mergeRequest.read(projectId, number),
    // The server already took its time to answer, and a refusal stays the same.
    retry: false,
    staleTime: 30_000,
    refetchInterval: ({ state }) => (state.data?.pipeline === "running" ? 30_000 : false),
  });
}
