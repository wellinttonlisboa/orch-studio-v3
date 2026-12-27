import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { inOrder, type Project } from "@/domain/project/project";

const inUse = (projects: Project[]) =>
  inOrder(projects.filter((own) => own.archivedAtUnixMs === null));

const putAway = (projects: Project[]) =>
  projects
    .filter((own) => own.archivedAtUnixMs !== null)
    .toSorted((left, right) => (right.archivedAtUnixMs ?? 0) - (left.archivedAtUnixMs ?? 0));

function useEveryProject(select: (projects: Project[]) => Project[]) {
  const { project } = useGateways();
  return useQuery({
    queryKey: ["projects", project.kind],
    queryFn: () => project.listProjects(),
    select,
  });
}

/** Projects in use, the pinned ones first. */
export function useProjects() {
  return useEveryProject(inUse);
}

/** Projects that were put away, the last one first. */
export function useArchivedProjects() {
  return useEveryProject(putAway);
}
