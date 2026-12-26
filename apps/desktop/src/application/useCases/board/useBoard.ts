import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useBoard(projectId: string | null) {
  const { board } = useGateways();
  return useQuery({
    queryKey: ["board", projectId, board.kind],
    enabled: Boolean(projectId),
    queryFn: () => board.getBoard(projectId as string),
  });
}
