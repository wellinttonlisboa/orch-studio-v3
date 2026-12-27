import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";

/** What the issues of a project can be narrowed by. Asks the tracker. */
export function useIssueFilters(projectId: string, enabled: boolean) {
  const { issue } = useGateways();
  return useQuery({
    queryKey: issueQueryKeys.filters(projectId),
    enabled: enabled,
    queryFn: () => issue.getFilters(projectId),
    // The tracker already took its time to answer, and a refusal stays the same.
    retry: false,
    staleTime: 5 * 60_000,
  });
}
