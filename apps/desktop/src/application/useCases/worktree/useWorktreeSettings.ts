import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Worktree on create and copy-on-write of the project. */
export function useWorktreeSettings(projectId: string | null) {
  const { worktree } = useGateways();
  return useQuery({
    queryKey: ["worktree", "settings", projectId, worktree.kind],
    queryFn: () => worktree.getWorktreeSettings(projectId as string),
    enabled: Boolean(projectId),
  });
}
