import { useSprintReport } from "@/application/useCases/sprints/useSprintReport";
import { useSprints } from "@/application/useCases/sprints/useSprints";

/** The sprint that is going on, of the project or of all of them, and how far it is. */
export function useCurrentSprint(projectId: string | null) {
  const ofProject = useSprints("project", projectId).data ?? [];
  const ofAll = useSprints("global", null).data ?? [];
  const sprint = [...ofProject, ...ofAll].find((own) => own.status === "active") ?? null;
  const owner = sprint?.scope === "project" ? projectId : null;
  const report = useSprintReport(sprint?.scope ?? "global", owner, sprint?.id ?? null).data;
  return sprint && report ? { sprint, report } : null;
}
