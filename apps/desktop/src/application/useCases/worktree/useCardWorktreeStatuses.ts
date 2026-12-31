import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Branch and diff of every card of the project. */
export function useCardWorktreeStatuses(projectId: string | null) {
  const { worktree } = useGateways();
  return useQuery({
    queryKey: ["worktree", "statuses", projectId, worktree.kind],
    queryFn: () => worktree.listCardWorktreeStatuses(projectId as string),
    enabled: Boolean(projectId),
  });
}
