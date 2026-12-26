import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";
import type { StageAgents } from "@/domain/agentProfile/stageAgents";

export function useSaveStageAgents(projectId: string | null) {
  const { agentProfile } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (agents: StageAgents) => agentProfile.saveStageAgents(projectId, agents),
    // The picks for every project also change what each project ends up with.
    onSuccess: () => queryClient.invalidateQueries({ queryKey: agentProfileQueryKeys.all }),
  });
}
