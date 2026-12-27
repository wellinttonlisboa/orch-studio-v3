import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";

type Sent = { message: string; agent: SessionAgent };

export function useSendAgentSessionMessage(projectId: string, sessionId: string) {
  const { agentSession } = useGateways();
  const client = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ message, agent }: Sent) =>
      agentSession.sendAgentSessionMessage(projectId, sessionId, message, agent),
    onSuccess: (session) => {
      client.setQueryData(["agent-session", projectId, sessionId], session);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
  });
}
