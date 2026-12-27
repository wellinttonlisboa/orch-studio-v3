import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";

/** A whole issue. */
export function useIssue(projectId: string, number: number | null) {
  const { issue } = useGateways();
  return useQuery({
    queryKey: issueQueryKeys.one(projectId, number),
    enabled: number !== null,
    queryFn: () => issue.read(projectId, number as number),
    // The tracker already took its time to answer, and a refusal stays the same.
    retry: false,
  });
}
