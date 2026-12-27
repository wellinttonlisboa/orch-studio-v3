import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UsagePrivacySettings } from "@/domain/usage/usagePrivacySettings";

export function useUpdateUsagePrivacySettings() {
  const { usage } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (settings: UsagePrivacySettings) => usage.updateUsagePrivacySettings(settings),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["usage", "privacy"] });
    },
  });
}
