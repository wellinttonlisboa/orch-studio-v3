import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { refreshQueries } from "@/application/refreshQueries";
import type { WorktreeRemovalChoice } from "@/domain/worktree/worktreeRemovalAsk";

/** Keep or remove a card worktree after the ask. */
export function useAnswerWorktreeRemoval(projectId: string | null) {
  const { worktree } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: { cardId: string; choice: WorktreeRemovalChoice; force: boolean }) =>
      worktree.answerWorktreeRemoval(projectId as string, input.cardId, input.choice, input.force),
    meta: { announceFailure: true },
    onSuccess: async () => {
      await Promise.all([
        refreshQueries(client, ["worktree"]),
        refreshQueries(client, ["boardProjection"]),
      ]);
    },
  });
}
