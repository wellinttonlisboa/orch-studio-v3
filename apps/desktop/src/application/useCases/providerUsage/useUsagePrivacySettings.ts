import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useUsagePrivacySettings() {
  const { providerUsage } = useGateways();
  return useQuery({
    queryKey: ["providerUsage", "privacy", providerUsage.kind],
    queryFn: () => providerUsage.getUsagePrivacySettings(),
  });
}
