import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useGateways } from "@/app/composition";
import { projectsHubQueryKey } from "@/application/useCases/projects/projectsHubQueryKey";
import { vaultQueryKeys } from "@/application/useCases/vault/vaultQueryKeys";
import type { VaultDeleteSecretInput } from "@/domain/vault/vaultSecret";

export function useDeleteVaultSecret() {
  const { vault } = useGateways();
  const transportKind = vault.kind;
  const queryClient = useQueryClient();
  const { t } = useTranslation();

  return useMutation({
    mutationFn: (input: VaultDeleteSecretInput) => vault.deleteSecret(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: vaultQueryKeys.all });
      await queryClient.invalidateQueries({ queryKey: projectsHubQueryKey(transportKind) });
      toast.success(t("vault.toast.deleted"));
    },
    onError: () => {
      toast.error(t("vault.toast.error"));
    },
  });
}
