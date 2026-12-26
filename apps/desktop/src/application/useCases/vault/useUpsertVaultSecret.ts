import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useGateways } from "@/app/composition";
import { vaultQueryKeys } from "@/application/useCases/vault/vaultQueryKeys";
import type { VaultSecretUpsertInput } from "@/domain/vault/vaultSecret";

export function useUpsertVaultSecret() {
  const { vault } = useGateways();
  const queryClient = useQueryClient();
  const { t } = useTranslation();

  return useMutation({
    mutationFn: (input: VaultSecretUpsertInput) => vault.upsertSecret(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: vaultQueryKeys.all });
      toast.success(t("vault.toast.saved"));
    },
    onError: () => {
      toast.error(t("vault.toast.error"));
    },
  });
}
