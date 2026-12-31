import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Diffs of a card worktree, optionally one file. */
export function useCardGitDiffs(
  projectId: string | null,
  cardId: string | null,
  path?: string | null,
) {
  const { cardGit } = useGateways();
  return useQuery({
    queryKey: ["card-git", "diff", projectId, cardId, path ?? "", cardGit.kind],
    enabled: Boolean(projectId && cardId),
    queryFn: () => cardGit.getDiffs(projectId as string, cardId as string, path ?? undefined),
  });
}
