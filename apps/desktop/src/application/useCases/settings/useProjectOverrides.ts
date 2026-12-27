import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";

/** What each project does in its own way. */
export function useProjectOverrides() {
  const { settings } = useGateways();
  return useQuery({
    queryKey: [...settingsQueryKeys.projectOverrides, settings.kind],
    queryFn: () => settings.listProjectOverrides(),
  });
}
