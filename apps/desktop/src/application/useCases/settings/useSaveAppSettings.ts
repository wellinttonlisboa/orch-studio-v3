import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { AppSettings } from "@/domain/settings/appSettings";

/** Changes one thing of what is on file, so two changes in a row do not undo each other. */
export function useSaveAppSettings() {
  const { settings } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "app-settings" },
    mutationFn: async (change: Partial<AppSettings>) =>
      settings.updateAppSettings({ ...(await settings.getAppSettings()), ...change }),
    onSuccess: (saved) => queryClient.setQueryData(["settings", "app", settings.kind], saved),
  });
}
