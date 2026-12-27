import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { ListAutomationRunsParams } from "@/application/ports/automationsGateway";

export function useAutomationRuns(params: ListAutomationRunsParams & { enabled?: boolean }) {
  const { automations } = useGateways();
  const { enabled = true, ...listParams } = params;

  return useQuery({
    queryKey: ["automations", "runs", listParams, automations.kind],
    enabled,
    queryFn: () => automations.listAutomationRuns(listParams),
    refetchInterval: 30_000,
  });
}
