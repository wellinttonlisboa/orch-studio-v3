import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useScheduledRoutines(projectId?: string | null, enabled = true) {
  const { automations } = useGateways();

  return useQuery({
    queryKey: ["automations", "scheduledRoutines", projectId, automations.kind],
    enabled,
    queryFn: () => automations.listScheduledRoutines(projectId),
  });
}
