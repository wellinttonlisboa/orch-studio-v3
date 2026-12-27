import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { sessionDurableQueryKeys } from "@/application/useCases/sessionDurable/sessionDurableQueryKeys";

/** Ends the copy of a conversation. Its changes go to the project, or are lost. */
export function useCloseSessionCopy(projectId: string, sessionId: string) {
  const { agentSession, sessionDurable } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (bring: boolean) => agentSession.closeCopy(sessionId, bring),
    onSuccess: () =>
      Promise.all([
        client.invalidateQueries({ queryKey: ["agent-session", projectId, sessionId] }),
        client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
        client.invalidateQueries({
          queryKey: sessionDurableQueryKeys.checkpoints(sessionId, sessionDurable.kind),
        }),
        client.invalidateQueries({ queryKey: ["git-status", projectId] }),
      ]),
  });
}
