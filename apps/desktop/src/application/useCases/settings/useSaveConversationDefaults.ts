import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";
import type { ConversationChoices } from "@/domain/settings/conversationDefaults";

/** Changes one thing of what is on file, so two changes in a row do not undo each other. */
export function useSaveConversationDefaults(projectId: string | null) {
  const { settings } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "conversation-defaults" },
    mutationFn: async (change: Partial<ConversationChoices>) => {
      const { own } = await settings.getConversationDefaults(projectId);
      return settings.saveConversationDefaults(projectId, { ...own, ...change });
    },
    // The general ones also change what comes out in each project.
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.conversations }),
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.projectOverrides }),
      ]),
  });
}
