import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { BoardProjectionFilters } from "@/application/ports/boardGateway";

export function useBoardProjection(projectId: string | null, filters: BoardProjectionFilters) {
  const { board } = useGateways();
  return useQuery({
    queryKey: ["boardProjection", projectId, board.kind, filters],
    enabled: Boolean(projectId),
    queryFn: () => board.getBoardProjection(projectId as string, filters),
    // Runs end on their own; nothing else tells the board.
    refetchInterval: ({ state }) => {
      const asks = state.data?.cards.some((card) => card.needsYouReason === "agent_request");
      return state.data?.agentWorkingCount || asks ? 3_000 : false;
    },
  });
}
