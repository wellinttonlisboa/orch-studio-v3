import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCardStageHookExecutions(
  projectId: string | null,
  cardId: string | null,
  limit = 20,
) {
  const { stageHooks } = useGateways();

  return useQuery({
    queryKey: ["stageHookExecutions", projectId, cardId, limit, stageHooks.kind],
    enabled: Boolean(projectId) && Boolean(cardId),
    queryFn: () =>
      stageHooks.listCardStageHookExecutions(projectId as string, cardId as string, limit),
  });
}
