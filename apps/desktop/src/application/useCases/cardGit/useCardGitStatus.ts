import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Git snapshot of one card worktree. */
export function useCardGitStatus(projectId: string | null, cardId: string | null) {
  const { cardGit } = useGateways();
  return useQuery({
    queryKey: ["card-git", "status", projectId, cardId, cardGit.kind],
    enabled: Boolean(projectId && cardId),
    queryFn: () => cardGit.getStatus(projectId as string, cardId as string),
  });
}
