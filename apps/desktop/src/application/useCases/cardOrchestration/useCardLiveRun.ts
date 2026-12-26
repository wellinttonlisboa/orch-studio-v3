import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCardLiveRun(projectId: string | null, cardId: string) {
  const { cardOrchestration } = useGateways();
  return useQuery({
    queryKey: ["cardOrchestration", "liveRun", projectId, cardId, cardOrchestration.kind],
    enabled: Boolean(projectId && cardId),
    queryFn: () => cardOrchestration.getLiveRun(projectId as string, cardId),
    refetchInterval: (query) => {
      const status = query.state.data?.status;
      return status === "running" ? 2_000 : false;
    },
  });
}
