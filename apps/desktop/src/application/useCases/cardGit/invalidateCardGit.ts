import type { QueryClient } from "@tanstack/react-query";
import { refreshQueries } from "@/application/refreshQueries";

/** Reloads card git, worktree chips, and the board after a git write. */
export async function invalidateCardGit(
  client: QueryClient,
  projectId: string,
  cardId: string,
): Promise<void> {
  await refreshQueries(client, ["card-git"]);
  await refreshQueries(client, ["worktree"]);
  await refreshQueries(client, ["boardProjection"]);
  await client.invalidateQueries({ queryKey: ["card-git", "status", projectId, cardId] });
}
