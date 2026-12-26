import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useWorktreeDrift(projectId: string | null, cardId: string | null) {
  const { worktree } = useGateways();
  return useQuery({
    queryKey: ["worktree", "drift", projectId, cardId],
    enabled: Boolean(projectId && cardId),
    queryFn: () => worktree.getWorktreeDrift(projectId as string, cardId as string),
  });
}
