import { useEffect } from "react";
import { useProjects } from "@/application/useCases/useProjects";
import { useUiStore } from "@/stores/uiStore";

/** Resolves the persisted active project against the registry list. */
export function useActiveProject() {
  const activeProjectId = useUiStore((s) => s.activeProjectId);
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const projectsQuery = useProjects();

  useEffect(() => {
    const projects = projectsQuery.data;
    if (!projects) {
      return;
    }
    if (projects.length === 0) {
      if (activeProjectId !== null) {
        setActiveProjectId(null);
      }
      return;
    }
    const stillValid = activeProjectId && projects.some((p) => p.id === activeProjectId);
    if (!stillValid) {
      setActiveProjectId(projects[0]?.id ?? null);
    }
  }, [activeProjectId, projectsQuery.data, setActiveProjectId]);

  const activeProject =
    projectsQuery.data?.find((p) => p.id === activeProjectId) ?? projectsQuery.data?.[0] ?? null;

  return {
    projectsQuery,
    activeProjectId: activeProject?.id ?? null,
    activeProject,
    setActiveProjectId,
  };
}
