import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";
import type { StageAgents } from "@/domain/agentProfile/stageAgents";

/** Changes one thing of what is on file, so two changes in a row do not undo each other. */
export function useSaveStageAgents(projectId: string | null) {
  const { agentProfile } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "stage-agents" },
    mutationFn: async (change: (agents: StageAgents) => StageAgents) =>
      agentProfile.saveStageAgents(projectId, change(await agentProfile.getStageAgents(projectId))),
    // The picks for every project also change what each project ends up with.
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: agentProfileQueryKeys.all }),
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.projectOverrides }),
      ]),
  });
}
