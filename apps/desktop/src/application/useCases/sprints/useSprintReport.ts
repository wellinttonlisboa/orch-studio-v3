import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { SprintScope } from "@/domain/sprints/sprintScope";

export function useSprintReport(
  scope: SprintScope,
  projectId: string | null,
  sprintId: string | null,
) {
  const { sprint } = useGateways();
  const enabled = Boolean(sprintId) && (scope === "global" || Boolean(projectId));
  return useQuery({
    queryKey: ["sprintReport", scope, projectId, sprintId, sprint.kind],
    enabled,
    queryFn: () => sprint.getSprintReport(scope, projectId, sprintId as string),
  });
}
