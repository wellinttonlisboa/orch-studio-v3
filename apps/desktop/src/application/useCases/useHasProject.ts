import { useProjects } from "@/application/useCases/useProjects";
import { useUiStore } from "@/stores/uiStore";

/** Whether there is a project to work in. Until the list is read, the last one that was open tells. */
export function useHasProject(): boolean {
  const lastOpen = useUiStore((s) => s.activeProjectId);
  const projects = useProjects().data;
  return projects ? projects.length > 0 : lastOpen !== null;
}
