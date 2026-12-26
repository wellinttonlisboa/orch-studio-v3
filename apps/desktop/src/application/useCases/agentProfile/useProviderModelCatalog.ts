import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";

export function useProviderModelCatalog(enabled = true) {
  const { agentProfile } = useGateways();
  return useQuery({
    queryKey: agentProfileQueryKeys.catalog(agentProfile.kind),
    queryFn: () => agentProfile.listProviderModelCatalog(),
    enabled,
  });
}
