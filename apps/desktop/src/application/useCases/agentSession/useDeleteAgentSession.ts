import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useDeleteAgentSession(projectId: string | null) {
  const { agentSession } = useGateways();
  const client = useQueryClient();
  const queryKey = ["agent-sessions", projectId, agentSession.kind] as const;

  return useMutation({
    mutationFn: (sessionId: string) =>
      agentSession.deleteAgentSession(projectId as string, sessionId),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey });
    },
  });
}
