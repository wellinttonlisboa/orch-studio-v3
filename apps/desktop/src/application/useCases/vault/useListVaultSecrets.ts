import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { vaultQueryKeys } from "@/application/useCases/vault/vaultQueryKeys";

export function useListVaultSecrets(scope: "global" | "project", projectId: string | null) {
  const { vault } = useGateways();
  const enabled = scope === "global" || Boolean(projectId);
  return useQuery({
    queryKey: vaultQueryKeys.secrets(scope, projectId),
    queryFn: () => vault.listSecrets(scope, projectId),
    enabled,
  });
}
