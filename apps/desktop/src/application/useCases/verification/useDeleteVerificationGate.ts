import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { invalidateVerificationGateQueries } from "@/application/useCases/verification/invalidateVerificationQueries";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";

export function useDeleteVerificationGate(projectId: string | null) {
  const { verification, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ gateId, stage }: { gateId: string; stage: CardJourneyStep }) =>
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
