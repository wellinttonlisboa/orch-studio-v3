import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { copyMergeQueryKey } from "@/application/useCases/agentSession/copyMergeQueryKey";
import type { CopyMerge, MergeChoice } from "@/domain/agentSession/copyMerge";

/** Decides conflicts, or begins again. The project stays as it is. */
export function useDecideCopyMerge(sessionId: string) {
  const { copyMerge } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (decision: MergeChoice[] | "start_over") =>
      decision === "start_over"
        ? copyMerge.startOver(sessionId)
        : copyMerge.choose(sessionId, decision),
    onSuccess: (work) => {
      // The files did not change, and looking at all of them again takes a while.
      client.setQueriesData<CopyMerge>({ queryKey: copyMergeQueryKey(sessionId) }, (own) =>
        own ? { ...own, work } : own,
      );
      return client.invalidateQueries({ queryKey: ["agent-session-copy", sessionId] });
    },
  });
}
