import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { projectActionsKey } from "@/application/useCases/projectAction/projectActionsKey";
import type { ProjectAction } from "@/domain/projectAction/projectAction";

const NONE: ProjectAction[] = [];

/** Actions of a project, the ones of the team first. */
export function useActionsOfProject(projectId: string | null): ProjectAction[] {
  const { projectAction } = useGateways();
  const found = useQuery({
    queryKey: projectActionsKey(projectId),
    enabled: projectId !== null,
    queryFn: () => projectAction.list(projectId as string),
  });
  return found.data ?? NONE;
}
