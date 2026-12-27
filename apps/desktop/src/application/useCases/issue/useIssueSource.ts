import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { issueQueryKeys } from "@/application/useCases/issue/issueQueryKeys";

/** Where the issues of a project come from. */
export function useIssueSource(projectId: string | null) {
  const { issue } = useGateways();
  return useQuery({
    queryKey: issueQueryKeys.source(projectId),
    enabled: projectId !== null,
    queryFn: () => issue.getSource(projectId as string),
  });
}
