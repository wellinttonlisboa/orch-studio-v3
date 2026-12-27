import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Asks the agent of a conversation to sum up what it remembers. */
export function useSumUpAgentSession(projectId: string, sessionId: string) {
  const { agentSession } = useGateways();
  const client = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => agentSession.sumUpAgentSession(projectId, sessionId),
    onSuccess: (session) => {
      client.setQueryData(["agent-session", projectId, sessionId], session);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
  });
}
