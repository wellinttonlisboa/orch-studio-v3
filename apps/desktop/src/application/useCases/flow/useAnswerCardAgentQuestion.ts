import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useAnswerCardAgentQuestion(projectId: string | null, cardId: string) {
  const { flow, cardOrchestration } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: { questionId: string; answer: string }) =>
      flow.answerQuestion(projectId as string, input.questionId, input.answer),
    onSuccess: async () => {
      await queryClient.invalidateQueries({
        queryKey: ["flow", "questions", projectId, cardId, flow.kind],
      });
      await queryClient.invalidateQueries({ queryKey: ["board", projectId] });
      await queryClient.invalidateQueries({
        queryKey: ["cardJourney", projectId, cardId],
      });
      await queryClient.invalidateQueries({
        queryKey: ["cardOrchestration", "reconcile", projectId, cardId, cardOrchestration.kind],
      });
    },
  });
}
