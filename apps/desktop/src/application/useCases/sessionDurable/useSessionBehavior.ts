import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { sessionDurableQueryKeys } from "@/application/useCases/sessionDurable/sessionDurableQueryKeys";
import type { SessionBehavior } from "@/domain/sessionDurable/sessionDurable";

export function useSessionBehavior(sessionId: string | null, enabled = true) {
  const { sessionDurable } = useGateways();
  return useQuery({
    queryKey: sessionDurableQueryKeys.behavior(sessionId, sessionDurable.kind),
    queryFn: () => sessionDurable.getSessionBehavior(sessionId as string),
    enabled: Boolean(sessionId) && enabled,
  });
}

export function useUpdateSessionBehavior(sessionId: string | null) {
  const { sessionDurable } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (behavior: SessionBehavior) =>
      sessionDurable.updateSessionBehavior(sessionId as string, behavior),
    onSuccess: (saved) => {
      queryClient.setQueryData(
        sessionDurableQueryKeys.behavior(sessionId, sessionDurable.kind),
        saved,
      );
    },
  });
}
