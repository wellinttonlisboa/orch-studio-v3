import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";
import type { NewProjectDefaults } from "@/domain/project/newProjectDefaults";

/** What is done with the projects that come to this computer. */
export function useNewProjectDefaults() {
  const { project } = useGateways();
  return useQuery({
    queryKey: settingsQueryKeys.newProjects(project.kind),
    queryFn: () => project.getNewProjectDefaults(),
  });
}

/** Changes one thing of what is on file, so two changes in a row do not undo each other. */
export function useSaveNewProjectDefaults() {
  const { project } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "new-projects" },
    mutationFn: async (change: Partial<NewProjectDefaults>) =>
      project.saveNewProjectDefaults({ ...(await project.getNewProjectDefaults()), ...change }),
    onSuccess: (saved) => client.setQueryData(settingsQueryKeys.newProjects(project.kind), saved),
  });
}
