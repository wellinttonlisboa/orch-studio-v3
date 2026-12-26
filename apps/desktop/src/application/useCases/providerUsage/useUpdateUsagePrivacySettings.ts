import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { UsagePrivacySettings } from "@/domain/providerUsage/usagePrivacySettings";

export function useUpdateUsagePrivacySettings() {
  const { providerUsage } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (settings: UsagePrivacySettings) =>
      providerUsage.updateUsagePrivacySettings(settings),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["providerUsage", "privacy"] });
    },
  });
}
