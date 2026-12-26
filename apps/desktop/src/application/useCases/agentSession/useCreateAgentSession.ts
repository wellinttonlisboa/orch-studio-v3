import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCreateAgentSession(projectId: string | null) {
  const { agentSession } = useGateways();
  const client = useQueryClient();
  const queryKey = ["agent-sessions", projectId, agentSession.kind] as const;

  return useMutation({
    mutationFn: (input: { title: string; providerSlug: string }) =>
      agentSession.createAgentSession(projectId as string, input.title, input.providerSlug),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey });
    },
  });
}
