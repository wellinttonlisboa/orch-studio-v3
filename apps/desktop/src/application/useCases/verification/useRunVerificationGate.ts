import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import {
  invalidateVerificationGateQueries,
  invalidateVerificationRunQueries,
} from "@/application/useCases/verification/invalidateVerificationQueries";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";

export function useRunVerificationGate(projectId: string | null, cardId: string | null) {
  const { verification, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ gateId, stage }: { gateId: string; stage: CardJourneyStep }) =>
      verification
        .runVerificationGate(projectId as string, cardId as string, gateId)
        .then((run) => ({ run, stage })),
    onSuccess: async ({ stage }) => {
      if (!projectId || !cardId) {
        return;
      }
      await Promise.all([
        invalidateVerificationRunQueries(
          queryClient,
          projectId,
          cardId,
          verification.kind,
          board.kind,
          stage,
        ),
        invalidateVerificationGateQueries(queryClient, projectId, verification.kind, stage),
      ]);
    },
  });
}
