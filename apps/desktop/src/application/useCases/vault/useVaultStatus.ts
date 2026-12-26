import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { vaultQueryKeys } from "@/application/useCases/vault/vaultQueryKeys";

export function useVaultStatus() {
  const { vault } = useGateways();
  return useQuery({
    queryKey: vaultQueryKeys.status(),
    queryFn: () => vault.getStatus(),
    staleTime: 60_000,
  });
}
