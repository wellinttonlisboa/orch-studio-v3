import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateRunOwners } from "@/application/useCases/agentRun/invalidateRunOwners";

export function useStopAgentSession(projectId: string, sessionId: string) {
  const { agentSession } = useGateways();
  const client = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => agentSession.stopAgentSession(projectId, sessionId),
    onSettled: () => invalidateRunOwners(client, projectId),
  });
}
