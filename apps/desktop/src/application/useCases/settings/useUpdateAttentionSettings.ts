import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { UpdateAttentionSettingsInput } from "@/domain/settings/attentionSettings";

export function useUpdateAttentionSettings() {
  const { attentionSettings } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: UpdateAttentionSettingsInput) =>
      attentionSettings.updateAttentionSettings(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["settings", "attentionShortcuts"] });
    },
  });
}
