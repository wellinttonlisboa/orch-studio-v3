import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { specKitQueryKeys } from "@/application/useCases/specKit/specKitQueryKeys";

export function useSpecKitArtifacts(projectId: string, cardId: string) {
  const { specKit } = useGateways();
  return useQuery({
    queryKey: specKitQueryKeys.artifacts(projectId, cardId, specKit.kind),
    queryFn: () => specKit.listArtifacts(projectId, cardId),
    enabled: Boolean(projectId && cardId),
  });
}
