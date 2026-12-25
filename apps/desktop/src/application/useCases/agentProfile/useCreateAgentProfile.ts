import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useGateways } from "@/app/composition";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";

export function useCreateAgentProfile() {
  const { agentProfile } = useGateways();
  const queryClient = useQueryClient();
  const { t } = useTranslation();

  return useMutation({
    mutationFn: (profile: AgentProfile) => agentProfile.createAgentProfile(profile),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: agentProfileQueryKeys.all });
    },
    onError: () => {
      toast.error(t("agentProfiles.toast.error"));
    },
  });
}
