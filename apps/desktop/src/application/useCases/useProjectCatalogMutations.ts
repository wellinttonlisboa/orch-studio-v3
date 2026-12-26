import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { ProjectCloneResult } from "@/domain/project/projectCloneResult";
import { useUiStore } from "@/stores/uiStore";

export function useProjectCatalogMutations() {
  const { project } = useGateways();
  const queryClient = useQueryClient();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);

  const invalidateProjects = async () => {
    await queryClient.invalidateQueries({ queryKey: ["projects", project.kind] });
    await queryClient.invalidateQueries({ queryKey: ["projects", "hub", project.kind] });
  };

  const activateProject = useMutation({
    mutationFn: (id: string) => project.activateProject(id),
    onSuccess: async (updated) => {
      setActiveProjectId(updated.id);
      await invalidateProjects();
    },
  });

  const toggleProjectFavorite = useMutation({
    mutationFn: (input: { id: string; favorite?: boolean }) =>
      project.toggleProjectFavorite(input.id, input.favorite),
    onSuccess: invalidateProjects,
  });

  const cloneGitHubProject = useMutation({
    mutationFn: (input: {
      repo: string;
      destinationDir: string;
      displayName?: string;
      initializeOrch?: boolean;
    }) => project.cloneGitHubProject(input),
    onSuccess: async (result: ProjectCloneResult) => {
      setActiveProjectId(result.project.id);
      await invalidateProjects();
    },
  });

  return { activateProject, toggleProjectFavorite, cloneGitHubProject };
}
