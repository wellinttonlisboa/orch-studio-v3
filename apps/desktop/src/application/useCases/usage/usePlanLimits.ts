import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { useUsagePrivacySettings } from "@/application/useCases/usage/useUsagePrivacySettings";

/** Each question starts the CLIs. */
const RECENT_MS = 2 * 60_000;

/** Limits of the plans of the installed CLIs. They are asked while `seen`, and from time to time
 * when the person wants to know of them all the time. */
export function usePlanLimits(seen: boolean) {
  const { usage } = useGateways();
  const queryClient = useQueryClient();
  const settings = useUsagePrivacySettings().data;
  const always = settings?.quotaPollingEnabled ?? false;
  const queryKey = ["usage", "limits", usage.kind];
  const limits = useQuery({
    queryKey,
    enabled: seen || always,
    queryFn: () => usage.getPlanLimits(false),
    staleTime: RECENT_MS,
    refetchInterval: always && settings ? settings.quotaPollingIntervalSecs * 1_000 : false,
  });
  const again = useMutation({
    mutationFn: () => usage.getPlanLimits(true),
    onSuccess: (fresh) => queryClient.setQueryData(queryKey, fresh),
  });
  return { limits, askAgain: again.mutate, asking: again.isPending };
}
