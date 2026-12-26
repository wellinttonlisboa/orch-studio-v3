import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useGateways } from "@/app/composition";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";

export type ClearProjectAgentOverrideInput = {
  projectId: string;
  slug: string;
};

export function useClearProjectAgentOverride() {
  const { agentProfile } = useGateways();
  const queryClient = useQueryClient();
  const { t } = useTranslation();

  return useMutation({
    mutationFn: ({ projectId, slug }: ClearProjectAgentOverrideInput) =>
      agentProfile.clearProjectAgentOverride(projectId, slug),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: agentProfileQueryKeys.all });
    },
    onError: () => {
      toast.error(t("agentProfiles.toast.error"));
    },
  });
}
