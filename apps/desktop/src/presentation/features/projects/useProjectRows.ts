import { useMemo } from "react";
import { useProjectStandings } from "@/application/useCases/projects/useProjectStandings";
import { useProjects } from "@/application/useCases/useProjects";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import type { ProjectRow } from "@/domain/project/projectRow";

/** Every project in use, with what happens in it now. */
export function useProjectRows() {
  const hub = useProjectsHub();
  const projects = useProjects().data;
  const standingOf = useProjectStandings();
  const rows = useMemo((): ProjectRow[] => {
    // The name and the icon are the ones of now, even while the rest is read again.
    const byId = new Map(projects?.map((own) => [own.id, own]));
    return (hub.data ?? []).flatMap((entry) => {
      const project = byId.get(entry.id);
      return project ? [{ project, entry, standing: standingOf(entry.id) }] : [];
    });
  }, [hub.data, projects, standingOf]);
  return { rows, isLoading: hub.isLoading, isError: hub.isError, isSuccess: hub.isSuccess };
}
