import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateVerificationGateQueries } from "@/application/useCases/verification/invalidateVerificationQueries";
import type { UpsertVerificationGateInput } from "@/domain/verification/verificationGate";

export function useUpsertVerificationGate(_projectId: string | null) {
  const { verification, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: UpsertVerificationGateInput) => verification.upsertVerificationGate(input),
    onSuccess: async (_data, input) => {
      await Promise.all([
        invalidateVerificationGateQueries(
          queryClient,
          input.projectId,
          verification.kind,
          input.stage,
        ),
        queryClient.invalidateQueries({
          queryKey: ["boardProjection", input.projectId, board.kind],
        }),
      ]);
    },
  });
}
