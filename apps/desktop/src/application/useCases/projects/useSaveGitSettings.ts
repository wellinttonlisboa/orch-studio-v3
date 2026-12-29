import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { doctorReportQueryKey } from "@/application/useCases/doctor/doctorReportQueryKey";
import { projectsHubQueryKey } from "@/application/useCases/projects/projectsHubQueryKey";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";
import type { GitChoices } from "@/domain/project/gitSettings";

/** Changes one thing of what is on file, so two changes in a row do not undo each other. */
export function useSaveGitSettings(projectId: string | null) {
  const { project } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "git-settings" },
    mutationFn: async (change: Partial<GitChoices>) => {
      const { own } = await project.getGitSettings(projectId);
      return project.saveGitSettings(projectId, { ...own, ...change });
    },
    // The general ones also change what comes out in each project.
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.git }),
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.projectOverrides }),
        queryClient.invalidateQueries({ queryKey: projectsHubQueryKey(project.kind) }),
        queryClient.invalidateQueries({ queryKey: doctorReportQueryKey() }),
      ]),
  });
}
