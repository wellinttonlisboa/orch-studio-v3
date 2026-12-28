import type { QueryClient } from "@tanstack/react-query";

/** Refreshes everything computed from the stage of a card and from what happens around it. */
export async function invalidateCardSituation(
  queryClient: QueryClient,
  projectId: string,
  cardId: string,
): Promise<void> {
  await Promise.all(
    [
      ["board", projectId],
      ["boardProjection", projectId],
      ["cardJourney", projectId, cardId],
      ["cardOrchestration", "reconcile", projectId, cardId],
      ["project-attention", projectId],
      ["attention"],
      // The first run of the implementation makes the folder of the card.
      ["worktree", "spec", projectId, cardId],
      ["worktree", "drift", projectId, cardId],
      ["mergeRequests", projectId, "card", cardId],
    ].map((queryKey) => queryClient.invalidateQueries({ queryKey })),
  );
}
