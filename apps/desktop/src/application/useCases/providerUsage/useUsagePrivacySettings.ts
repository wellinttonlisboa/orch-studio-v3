import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useUsagePrivacySettings() {
  const { providerUsage } = useGateways();
  return useQuery({
    queryKey: ["providerUsage", "privacy", providerUsage.kind],
    queryFn: () => providerUsage.getUsagePrivacySettings(),
  });
}
