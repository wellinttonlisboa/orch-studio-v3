import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCardPipeline(projectId: string | null, cardId: string | null) {
  const { board } = useGateways();
  return useQuery({
    queryKey: ["cardPipeline", projectId, cardId, board.kind],
    enabled: Boolean(projectId && cardId),
    queryFn: () => board.getCardPipeline(projectId as string, cardId as string),
  });
}
