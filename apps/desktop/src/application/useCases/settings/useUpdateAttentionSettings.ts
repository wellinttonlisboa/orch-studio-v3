import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";
import type { AttentionSettings } from "@/domain/settings/attentionSettings";

/** Changes one thing of what is on file, so two changes in a row do not undo each other. */
export function useUpdateAttentionSettings() {
  const { attentionSettings } = useGateways();
  const queryClient = useQueryClient();
  const key = settingsQueryKeys.attention(attentionSettings.kind);

  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "attention-settings" },
    mutationFn: async (change: (settings: AttentionSettings) => AttentionSettings) =>
      attentionSettings.updateAttentionSettings(
        change(await attentionSettings.getAttentionSettings()),
      ),
    onMutate: async (change) => {
      await queryClient.cancelQueries({ queryKey: key });
      queryClient.setQueryData<AttentionSettings>(key, (own) => own && change(own));
    },
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: key }),
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.projectOverrides }),
      ]),
  });
}
