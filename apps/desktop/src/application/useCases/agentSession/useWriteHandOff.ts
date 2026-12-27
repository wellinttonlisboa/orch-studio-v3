import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Asks the agent for a summary that another conversation can begin with. */
export function useWriteHandOff(projectId: string, sessionId: string) {
  const { agentSession } = useGateways();
  const client = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => agentSession.writeHandOff(projectId, sessionId),
    onSuccess: (session) => {
      client.setQueryData(["agent-session", projectId, sessionId], session);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
  });
}
