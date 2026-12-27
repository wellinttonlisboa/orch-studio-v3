import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useUsagePrivacySettings() {
  const { usage } = useGateways();
  return useQuery({
    queryKey: ["usage", "privacy", usage.kind],
    queryFn: () => usage.getUsagePrivacySettings(),
  });
}
