import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";

/** How conversations begin in a project or, with null, in general. */
export function useConversationDefaults(projectId: string | null) {
  const { settings } = useGateways();
  return useQuery({
    queryKey: settingsQueryKeys.conversationsOf(projectId, settings.kind),
    queryFn: () => settings.getConversationDefaults(projectId),
  });
}
