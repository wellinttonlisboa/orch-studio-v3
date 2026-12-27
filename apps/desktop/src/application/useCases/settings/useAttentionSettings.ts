import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";

export function useAttentionSettings() {
  const { attentionSettings } = useGateways();

  return useQuery({
    queryKey: settingsQueryKeys.attention(attentionSettings.kind),
    queryFn: () => attentionSettings.getAttentionSettings(),
  });
}
