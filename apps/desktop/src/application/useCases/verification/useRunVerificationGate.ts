import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import {
  invalidateVerificationGateQueries,
  invalidateVerificationRunQueries,
} from "@/application/useCases/verification/invalidateVerificationQueries";
import type { CardWorkStage } from "@/domain/board/cardStage";

export function useRunVerificationGate(projectId: string | null, cardId: string | null) {
  const { verification, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ gateId, stage }: { gateId: string; stage: CardWorkStage }) =>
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
        ),
        invalidateVerificationGateQueries(queryClient, projectId, verification.kind, stage),
      ]);
    },
  });
}
