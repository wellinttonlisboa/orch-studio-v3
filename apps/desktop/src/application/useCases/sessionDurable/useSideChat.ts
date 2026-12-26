import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { sessionDurableQueryKeys } from "@/application/useCases/sessionDurable/sessionDurableQueryKeys";

export function useSideChatMessages(sessionId: string | null, enabled = true) {
  const { sessionDurable } = useGateways();
  return useQuery({
    queryKey: sessionDurableQueryKeys.sideChat(sessionId, sessionDurable.kind),
    queryFn: () => sessionDurable.listSideChatMessages(sessionId as string),
    enabled: Boolean(sessionId) && enabled,
  });
}

export function useSendSideChatMessage(sessionId: string | null) {
  const { sessionDurable } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (content: string) =>
      sessionDurable.sendSideChatMessage(sessionId as string, content),
    onSuccess: (messages) => {
      queryClient.setQueryData(
        sessionDurableQueryKeys.sideChat(sessionId, sessionDurable.kind),
        messages,
      );
    },
  });
}
