import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { copyMergeQueryKey } from "@/application/useCases/agentSession/copyMergeQueryKey";

/** Asks the agent of a conversation how the conflicts of its copy could end. */
export function useAskCopyMerge(projectId: string, sessionId: string) {
  const { copyMerge } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (conflicts: string[]) => copyMerge.ask(sessionId, conflicts),
    onSettled: () =>
      Promise.all([
        client.invalidateQueries({ queryKey: ["agent-session", projectId, sessionId] }),
        client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
        client.invalidateQueries({ queryKey: copyMergeQueryKey(sessionId) }),
      ]),
  });
}
