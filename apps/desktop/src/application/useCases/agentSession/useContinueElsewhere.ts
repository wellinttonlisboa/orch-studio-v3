import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";

type Next = { title: string; content: string; agent: SessionAgent };

/** Goes on with the work of a conversation in a new one. */
export function useContinueElsewhere(projectId: string, sessionId: string) {
  const { agentSession } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (next: Next) => agentSession.continueElsewhere(projectId, sessionId, next),
    onSuccess: (session) => {
      client.setQueryData(["agent-session", projectId, session.id], session);
      // Its separate copy may have gone to the new one.
      void client.invalidateQueries({ queryKey: ["agent-session", projectId, sessionId] });
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
  });
}
