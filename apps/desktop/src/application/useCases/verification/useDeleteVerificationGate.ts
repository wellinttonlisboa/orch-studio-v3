import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateVerificationGateQueries } from "@/application/useCases/verification/invalidateVerificationQueries";
import type { CardWorkStage } from "@/domain/board/cardStage";

export function useDeleteVerificationGate(projectId: string | null) {
  const { verification, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ gateId, stage }: { gateId: string; stage: CardWorkStage }) =>
      verification.deleteVerificationGate(projectId as string, gateId).then(() => stage),
    onSuccess: async (stage) => {
      if (!projectId) {
        return;
      }
      await Promise.all([
        invalidateVerificationGateQueries(queryClient, projectId, verification.kind, stage),
        queryClient.invalidateQueries({
          queryKey: ["boardProjection", projectId, board.kind],
        }),
      ]);
    },
  });
}
