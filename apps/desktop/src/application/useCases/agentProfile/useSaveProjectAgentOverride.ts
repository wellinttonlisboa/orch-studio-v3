import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useGateways } from "@/app/composition";
import { agentProfileQueryKeys } from "@/application/useCases/agentProfile/agentProfileQueryKeys";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";

export type SaveProjectAgentOverrideInput = {
  projectId: string;
  profile: AgentProfile;
};

export function useSaveProjectAgentOverride() {
  const { agentProfile } = useGateways();
  const queryClient = useQueryClient();
  const { t } = useTranslation();

  return useMutation({
    mutationFn: ({ projectId, profile }: SaveProjectAgentOverrideInput) =>
      agentProfile.saveProjectAgentOverride(projectId, profile.slug, {
        providerId: profile.providerId,
        modelId: profile.modelId,
        reasoningEffort: profile.reasoningEffort,
        permissionCeiling: profile.permissionCeiling,
        stageBindings: profile.stageBindings,
        skillIds: profile.skillIds,
        allowedMcpServers: profile.allowedMcpServers,
        systemInstructions: profile.systemInstructions,
      }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: agentProfileQueryKeys.all });
    },
    onError: () => {
      toast.error(t("agentProfiles.toast.error"));
    },
  });
}
