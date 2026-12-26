import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { projectsHubQueryKey } from "@/application/useCases/projects/projectsHubQueryKey";
import { vaultQueryKeys } from "@/application/useCases/vault/vaultQueryKeys";
import type { VaultSecretUpsertInput } from "@/domain/vault/vaultSecret";

export function useUpsertVaultSecret() {
  const { vault } = useGateways();
  const transportKind = vault.kind;
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: "vault.toast.error" },
    mutationFn: (input: VaultSecretUpsertInput) => vault.upsertSecret(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: vaultQueryKeys.all });
      await queryClient.invalidateQueries({ queryKey: projectsHubQueryKey(transportKind) });
    },
  });
}
