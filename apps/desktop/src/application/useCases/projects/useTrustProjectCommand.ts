import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { projectActionsKey } from "@/application/useCases/projectAction/projectActionsKey";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";

/** Lets a command that came with the repository run on this computer. */
export function useTrustProjectCommand(projectId: string) {
  const { project } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (command: string) => project.trustCommand(projectId, command),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: ["stageHooks"] }),
        queryClient.invalidateQueries({ queryKey: projectActionsKey(projectId) }),
        queryClient.invalidateQueries({ queryKey: ["verificationGates", projectId] }),
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.projectOverrides }),
      ]),
  });
}
