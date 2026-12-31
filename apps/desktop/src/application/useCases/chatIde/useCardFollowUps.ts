import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Follow-ups that wait for the agent of a card. */
export function useCardFollowUps(projectId: string, cardId: string) {
  const { cardFollowUp } = useGateways();
  return useQuery({
    queryKey: ["cardFollowUps", projectId, cardId, cardFollowUp.kind],
    queryFn: () => cardFollowUp.list(projectId, cardId),
  });
}
