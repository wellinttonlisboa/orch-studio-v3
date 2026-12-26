import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCardWorktreeSpec(projectId: string | null, cardId: string | null) {
  const { worktree } = useGateways();
  return useQuery({
    queryKey: ["worktree", "spec", projectId, cardId],
    enabled: Boolean(projectId && cardId),
    queryFn: () => worktree.getCardWorktreeSpec(projectId as string, cardId as string),
  });
}
