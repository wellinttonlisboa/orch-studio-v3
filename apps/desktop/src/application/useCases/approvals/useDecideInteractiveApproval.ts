import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { approvalsQueryKeys } from "@/application/useCases/approvals/approvalsQueryKeys";
import type { InteractiveApprovalDecision } from "@/domain/permissions/interactiveApproval";

export function useDecideInteractiveApproval() {
  const { approvals } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: "approvals.toast.error" },
    mutationFn: (payload: {
      approvalId: string;
      decision: InteractiveApprovalDecision;
      rationale?: string | null;
    }) => approvals.decideApproval(payload.approvalId, payload.decision, payload.rationale),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: approvalsQueryKeys.all });
    },
  });
}
