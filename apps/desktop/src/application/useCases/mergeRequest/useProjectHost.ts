import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mergeRequestQueryKeys } from "@/application/useCases/mergeRequest/mergeRequestQueryKeys";

/** The server of the project. Fails with a code for one that does not live in GitLab. */
export function useProjectHost(projectId: string | null) {
  const { mergeRequest } = useGateways();
  return useQuery({
    queryKey: mergeRequestQueryKeys.host(projectId),
    queryFn: () => mergeRequest.getHost(projectId as string),
    // The server already took its time to answer, and a refusal stays the same.
    retry: false,
    enabled: projectId !== null,
    staleTime: 60_000,
  });
}
