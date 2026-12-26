import type { QueryClient } from "@tanstack/react-query";
import type { TransportKind } from "@/application/ports/systemGateway";

export async function invalidateCardWorktreeQueries(
  queryClient: QueryClient,
  projectId: string,
  cardId: string,
  worktreeKind: TransportKind,
  boardKind: TransportKind,
): Promise<void> {
  await Promise.all([
    queryClient.invalidateQueries({ queryKey: ["worktree", "spec", projectId, cardId] }),
    queryClient.invalidateQueries({ queryKey: ["worktree", "drift", projectId, cardId] }),
    queryClient.invalidateQueries({
      queryKey: ["worktree", "assistedExit", projectId, cardId, worktreeKind],
    }),
    queryClient.invalidateQueries({ queryKey: ["cardJourney", projectId, cardId, boardKind] }),
    queryClient.invalidateQueries({ queryKey: ["board", projectId, boardKind] }),
    queryClient.invalidateQueries({ queryKey: ["boardProjection", projectId, boardKind] }),
  ]);
}
