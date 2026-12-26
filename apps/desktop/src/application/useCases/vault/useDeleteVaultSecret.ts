import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { projectsHubQueryKey } from "@/application/useCases/projects/projectsHubQueryKey";
import { vaultQueryKeys } from "@/application/useCases/vault/vaultQueryKeys";
import type { VaultDeleteSecretInput } from "@/domain/vault/vaultSecret";

export function useDeleteVaultSecret() {
  const { vault } = useGateways();
  const transportKind = vault.kind;
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: "vault.toast.error" },
    mutationFn: (input: VaultDeleteSecretInput) => vault.deleteSecret(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: vaultQueryKeys.all });
      await queryClient.invalidateQueries({ queryKey: projectsHubQueryKey(transportKind) });
    },
  });
}
