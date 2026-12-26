import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useCardAgentQuestions(projectId: string | null, cardId: string) {
  const { flow } = useGateways();
  return useQuery({
    queryKey: ["flow", "questions", projectId, cardId, flow.kind],
    enabled: Boolean(projectId),
    queryFn: async () => {
      const all = await flow.listQuestions(projectId as string, cardId);
      return all.filter((question) => question.cardId === cardId);
    },
  });
}
