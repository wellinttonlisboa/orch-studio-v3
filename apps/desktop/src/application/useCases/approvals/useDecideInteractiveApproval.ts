import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useGateways } from "@/app/composition";
import { approvalsQueryKeys } from "@/application/useCases/approvals/approvalsQueryKeys";
import type { InteractiveApprovalDecision } from "@/domain/permissions/interactiveApproval";

export function useDecideInteractiveApproval() {
  const { approvals } = useGateways();
  const queryClient = useQueryClient();
  const { t } = useTranslation();

  return useMutation({
    mutationFn: (payload: {
      approvalId: string;
      decision: InteractiveApprovalDecision;
      rationale?: string | null;
    }) => approvals.decideApproval(payload.approvalId, payload.decision, payload.rationale),
    onSuccess: async (_data, variables) => {
      await queryClient.invalidateQueries({ queryKey: approvalsQueryKeys.all });
      const key =
        variables.decision === "deny"
          ? "approvals.toast.denied"
          : variables.decision === "approve_for_session"
            ? "approvals.toast.approvedSession"
            : "approvals.toast.approvedOnce";
      toast.success(t(key));
    },
    onError: () => {
      toast.error(t("approvals.toast.error"));
    },
  });
}
