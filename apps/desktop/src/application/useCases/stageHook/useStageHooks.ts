import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { ListStageHooksParams } from "@/application/ports/stageHooksGateway";

export function useStageHooks(params: ListStageHooksParams & { enabled?: boolean }) {
  const { stageHooks } = useGateways();
  const { enabled = true, ...listParams } = params;

  return useQuery({
    queryKey: ["stageHooks", listParams, stageHooks.kind],
    enabled,
    queryFn: () => stageHooks.listStageHooks(listParams),
  });
}
