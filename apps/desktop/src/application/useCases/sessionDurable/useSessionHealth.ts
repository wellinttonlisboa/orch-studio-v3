import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { sessionDurableQueryKeys } from "@/application/useCases/sessionDurable/sessionDurableQueryKeys";

type Options = {
  stopping?: boolean;
  enabled?: boolean;
  refetchIntervalMs?: number;
};

export function useSessionHealth(sessionId: string | null, options: Options = {}) {
  const { sessionDurable } = useGateways();
  const { stopping, enabled = true, refetchIntervalMs = 5000 } = options;
  return useQuery({
    queryKey: [...sessionDurableQueryKeys.health(sessionId, sessionDurable.kind), stopping],
    queryFn: () => sessionDurable.getSessionHealth(sessionId as string, stopping),
    enabled: Boolean(sessionId) && enabled,
    refetchInterval: refetchIntervalMs,
  });
}
