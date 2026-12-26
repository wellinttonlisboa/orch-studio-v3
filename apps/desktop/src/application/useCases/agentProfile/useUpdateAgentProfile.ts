import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";

export function useUpdateAgentProfile() {
  const { agentProfile } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: "agentProfiles.toast.error" },
    mutationFn: (profile: AgentProfile) => agentProfile.updateAgentProfile(profile),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: agentProfileQueryKeys.all });
    },
  });
}
