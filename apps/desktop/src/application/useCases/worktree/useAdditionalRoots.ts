import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useAdditionalRoots(projectId: string | null) {
  const { worktree } = useGateways();

  return useQuery({
    queryKey: ["worktree", "additionalRoots", projectId, worktree.kind],
    enabled: Boolean(projectId),
    queryFn: () => worktree.listAdditionalRoots(projectId as string),
  });
}
