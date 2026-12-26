import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { specKitQueryKeys } from "@/application/useCases/specKit/specKitQueryKeys";

export function useSpecKitArtifact(projectId: string, cardId: string, relativePath: string) {
  const { specKit } = useGateways();
  return useQuery({
    queryKey: specKitQueryKeys.artifact(projectId, cardId, relativePath, specKit.kind),
    queryFn: () => specKit.readArtifact(projectId, cardId, relativePath),
    enabled: Boolean(projectId && cardId && relativePath),
  });
}
