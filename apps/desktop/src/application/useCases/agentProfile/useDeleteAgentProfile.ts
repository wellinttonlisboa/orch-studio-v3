import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";

export function useDeleteAgentProfile() {
  const { agentProfile } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: "agentProfiles.toast.error" },
    mutationFn: (slug: string) => agentProfile.deleteAgentProfile(slug),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: agentProfileQueryKeys.all });
    },
  });
}
