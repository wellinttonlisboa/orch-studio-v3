import { useNavigate } from "@tanstack/react-router";
import { toast } from "sonner";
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
import { useErrorText } from "@/presentation/hooks/useErrorText";

export type ProjectActions = {
  busy: boolean;
  activate: (projectId: string) => Promise<void>;
  /** Makes a project the one in use and goes to its board, or to another place of it. */
  open: (projectId: string, to?: "/board" | "/git") => Promise<void>;
  openTerminal: (projectId: string) => Promise<void>;
  prepareAndOpen: (entry: ProjectHubEntry) => Promise<void>;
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
  const errorText = useErrorText();
  const terminals = useBottomTerminals();
  const { activateProject } = useProjectCatalogMutations();
  const initialize = useInitializeProject();
  const change = useChangeProject();
  const archive = useArchiveProject();
  const activate = async (projectId: string) => {
    await activateProject.mutateAsync(projectId);
  };
  const open: ProjectActions["open"] = async (projectId, to = "/board") => {
    await activate(projectId);
    await navigate({ to });
  };
  return {
    ...own,
    busy: activateProject.isPending || initialize.isPending,
    activate,
    open,
    openTerminal: async (projectId) => {
      await activate(projectId);
      terminals.open({ type: "project", projectId });
    },
    prepareAndOpen: async (entry) => {
      try {
        await initialize.mutateAsync({ path: entry.path });
      } catch (error) {
        toast.error(errorText(error));
        return;
      }
      await open(entry.id);
    },
    change: (id, next) => change.mutate({ id, change: next }),
    archive: (project) => archive.put(project, true),
  };
}
