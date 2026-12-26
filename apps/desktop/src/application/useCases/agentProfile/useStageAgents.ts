import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";

/** Agents by stage of a project or, with null, of every project. */
export function useStageAgents(projectId: string | null) {
  const { agentProfile } = useGateways();
  return useQuery({
    queryKey: agentProfileQueryKeys.stages(projectId, agentProfile.kind),
    queryFn: () => agentProfile.getStageAgents(projectId),
  });
}
