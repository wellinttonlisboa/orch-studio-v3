import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useStopAgentSession(projectId: string | null, sessionId: string | null) {
  const { agentSession } = useGateways();
  const client = useQueryClient();
  const listKey = ["agent-sessions", projectId, agentSession.kind] as const;
  const detailKey = ["agent-session", projectId, sessionId, agentSession.kind] as const;

  return useMutation({
    mutationFn: () => agentSession.stopAgentSession(projectId as string, sessionId as string),
    onSuccess: (session) => {
      client.setQueryData(detailKey, session);
      void client.invalidateQueries({ queryKey: listKey });
    },
  });
}
