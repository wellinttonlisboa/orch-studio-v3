import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { SprintScope } from "@/domain/sprints/sprintScope";

export function useSprints(scope: SprintScope, projectId: string | null) {
  const { sprint } = useGateways();
  const enabled = scope === "global" || Boolean(projectId);
  return useQuery({
    queryKey: ["sprints", scope, projectId, sprint.kind],
    enabled,
    queryFn: () => sprint.listSprints(scope, projectId ?? undefined),
  });
}
