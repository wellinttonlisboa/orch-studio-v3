import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UsageWindow } from "@/domain/providerUsage/usageWindow";

export function useProviderUsageOverview(window: UsageWindow, projectId?: string | null) {
  const { providerUsage } = useGateways();
  return useQuery({
    queryKey: ["providerUsage", "overview", providerUsage.kind, window, projectId ?? null],
    queryFn: () =>
      providerUsage.getProviderUsageOverview({ window, projectId: projectId ?? undefined }),
  });
}
