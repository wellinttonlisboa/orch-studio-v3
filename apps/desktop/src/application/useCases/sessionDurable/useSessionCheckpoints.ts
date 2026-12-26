import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { sessionDurableQueryKeys } from "@/application/useCases/sessionDurable/sessionDurableQueryKeys";

export function useSessionCheckpoints(sessionId: string | null) {
  const { sessionDurable } = useGateways();
  return useQuery({
    queryKey: sessionDurableQueryKeys.checkpoints(sessionId, sessionDurable.kind),
    queryFn: () => sessionDurable.listCheckpoints(sessionId as string),
    enabled: Boolean(sessionId),
  });
}

export function useCreateSessionCheckpoint(sessionId: string | null) {
  const { sessionDurable } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (label?: string) =>
      sessionDurable.createCheckpoint(sessionId as string, label ?? null),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: sessionDurableQueryKeys.checkpoints(sessionId, sessionDurable.kind),
      });
    },
  });
}
