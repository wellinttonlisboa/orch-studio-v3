import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Asks the agent of a conversation what is worth to know the next time. */
export function useLearnFromConversation(projectId: string, sessionId: string) {
  const { agentSession } = useGateways();
  const client = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => agentSession.learn(projectId, sessionId),
    onSuccess: (session) => {
      client.setQueryData(["agent-session", projectId, sessionId], session);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
  });
}
