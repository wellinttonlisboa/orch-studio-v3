import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { BoardProjectionFilters } from "@/application/ports/boardGateway";

export function useBoardProjection(projectId: string | null, filters: BoardProjectionFilters) {
  const { board } = useGateways();
  return useQuery({
    queryKey: ["boardProjection", projectId, board.kind, filters],
    enabled: Boolean(projectId),
    queryFn: () => board.getBoardProjection(projectId as string, filters),
  });
}
