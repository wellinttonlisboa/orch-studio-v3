import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";

/** Whose key this computer has. Asks the tracker. */
export function useTrackerAccount(projectId: string, enabled: boolean) {
  const { issue } = useGateways();
  return useQuery({
    queryKey: issueQueryKeys.account(projectId),
    enabled: enabled,
    queryFn: () => issue.getAccount(projectId),
    // The tracker already took its time to answer, and a refusal stays the same.
    retry: false,
  });
}
