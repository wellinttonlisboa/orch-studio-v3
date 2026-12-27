import { useNavigate } from "@tanstack/react-router";
import {
  type ProjectChange,
  useChangeProject,
} from "@/application/useCases/projects/useChangeProject";
import { useInitializeProject } from "@/application/useCases/projects/useInitializeProject";
import { useProjectCatalogMutations } from "@/application/useCases/useProjectCatalogMutations";
import type { Project } from "@/domain/project/project";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { useArchiveProject } from "@/presentation/hooks/useArchiveProject";

export type ProjectActions = {
  busy: boolean;
  activate: (projectId: string) => Promise<void>;
  open: (projectId: string) => Promise<void>;
  openTerminal: (projectId: string) => Promise<void>;
  prepare: (entry: ProjectHubEntry) => void;
  change: (projectId: string, change: ProjectChange) => void;
  archive: (project: Project) => void;
  check: (projectId: string) => void;
  askToRemove: (project: Project) => void;
};

/** What the page of the projects does with one of them. */
export function useProjectActions(
  own: Pick<ProjectActions, "check" | "askToRemove">,
): ProjectActions {
  const navigate = useNavigate();
  const terminals = useBottomTerminals();
  const { activateProject } = useProjectCatalogMutations();
  const initialize = useInitializeProject();
  const change = useChangeProject();
  const archive = useArchiveProject();
  const activate = async (projectId: string) => {
    await activateProject.mutateAsync(projectId);
  };
  return {
    ...own,
    busy: activateProject.isPending || initialize.isPending,
    activate,
    open: async (projectId) => {
      await activate(projectId);
      await navigate({ to: "/board" });
    },
    openTerminal: async (projectId) => {
      await activate(projectId);
      terminals.open({ type: "project", projectId });
    },
    prepare: (entry) => initialize.mutate({ path: entry.path, initGit: !entry.git.hasGit }),
    change: (id, next) => change.mutate({ id, change: next }),
    archive: (project) => archive.put(project, true),
  };
}
