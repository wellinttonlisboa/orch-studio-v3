import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Asks that wait for Keep or Remove. */
export function useWorktreeRemovalAsks(projectId: string | null) {
  const { worktree } = useGateways();
  return useQuery({
    queryKey: ["worktree", "removal-asks", projectId, worktree.kind],
    queryFn: () => worktree.listWorktreeRemovalAsks(projectId as string),
    enabled: Boolean(projectId),
  });
}
