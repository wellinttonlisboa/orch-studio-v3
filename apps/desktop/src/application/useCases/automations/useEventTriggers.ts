import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { ListEventTriggersParams } from "@/application/ports/automationsGateway";

export function useEventTriggers(params: ListEventTriggersParams & { enabled?: boolean }) {
  const { automations } = useGateways();
  const { enabled = true, ...listParams } = params;

  return useQuery({
    queryKey: ["automations", "eventTriggers", listParams, automations.kind],
    enabled,
    queryFn: () => automations.listEventTriggers(listParams),
  });
}
