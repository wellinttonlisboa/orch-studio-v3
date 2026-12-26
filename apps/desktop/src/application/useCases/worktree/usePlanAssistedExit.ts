import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function usePlanAssistedExit(projectId: string | null, cardId: string | null) {
  const { worktree } = useGateways();

  return useQuery({
    queryKey: ["worktree", "assistedExit", projectId, cardId, worktree.kind],
    enabled: Boolean(projectId && cardId),
    queryFn: () => worktree.planAssistedExit(projectId as string, cardId as string),
  });
}
