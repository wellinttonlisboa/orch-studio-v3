import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";

export function useAnswerCardAgentQuestion(projectId: string | null, cardId: string) {
  const { flow } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: { questionId: string; answer: string }) =>
      flow.answerQuestion(projectId as string, input.questionId, input.answer),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId as string, cardId);
      await queryClient.invalidateQueries({
        queryKey: ["flow", "questions", projectId, cardId, flow.kind],
      });
    },
  });
}
