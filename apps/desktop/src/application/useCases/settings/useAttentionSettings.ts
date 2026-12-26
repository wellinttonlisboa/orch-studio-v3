import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useAttentionSettings() {
  const { attentionSettings } = useGateways();

  return useQuery({
    queryKey: ["settings", "attentionShortcuts", attentionSettings.kind],
    queryFn: () => attentionSettings.getAttentionSettings(),
  });
}
