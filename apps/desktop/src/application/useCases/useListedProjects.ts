import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { Project } from "@/domain/project/project";

const inUse = (projects: Project[]) => projects.filter((own) => own.archivedAtUnixMs === null);

/** Projects in use, in the order the catalog lists them. */
export function useListedProjects() {
  const { project } = useGateways();
  return useQuery({
    queryKey: ["projects", project.kind],
    queryFn: () => project.listProjects(),
    select: inUse,
  });
}
