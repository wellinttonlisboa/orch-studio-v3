import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useAttentionSettings() {
  const { attentionSettings } = useGateways();

  return useQuery({
    queryKey: ["settings", "attentionShortcuts", attentionSettings.kind],
    queryFn: () => attentionSettings.getAttentionSettings(),
  });
}
