import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCardJourney(projectId: string | null, cardId: string | null) {
  const { board } = useGateways();
  return useQuery({
    queryKey: ["cardJourney", projectId, cardId, board.kind],
    enabled: Boolean(projectId && cardId),
    queryFn: () => board.getCardJourney(projectId as string, cardId as string),
  });
}
