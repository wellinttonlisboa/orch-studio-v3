import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useAppSettings() {
  const { settings } = useGateways();
  return useQuery({
    queryKey: ["settings", "app", settings.kind],
    queryFn: () => settings.getAppSettings(),
  });
}
