import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";

export function useListAgentProfiles(enabled = true) {
  const { agentProfile } = useGateways();
  return useQuery({
    queryKey: agentProfileQueryKeys.global(agentProfile.kind),
    queryFn: () => agentProfile.listAgentProfiles(),
    enabled,
  });
}
