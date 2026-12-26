import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";

export function useListProjectAgentProfiles(projectId: string, enabled = true) {
  const { agentProfile } = useGateways();
  return useQuery({
    queryKey: agentProfileQueryKeys.project(projectId, agentProfile.kind),
    queryFn: () => agentProfile.listProjectAgentProfiles(projectId),
    enabled: enabled && projectId.length > 0,
  });
}
