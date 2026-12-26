import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";

export type ClearProjectAgentOverrideInput = {
  projectId: string;
  slug: string;
};

export function useClearProjectAgentOverride() {
  const { agentProfile } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: "agentProfiles.toast.error" },
    mutationFn: ({ projectId, slug }: ClearProjectAgentOverrideInput) =>
      agentProfile.clearProjectAgentOverride(projectId, slug),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: agentProfileQueryKeys.all });
    },
  });
}
