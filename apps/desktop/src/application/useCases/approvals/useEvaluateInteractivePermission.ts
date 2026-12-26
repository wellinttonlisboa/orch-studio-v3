import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { approvalsQueryKeys } from "@/application/useCases/approvals/approvalsQueryKeys";
import type { EvaluateInteractivePermissionInput } from "@/domain/permissions/interactiveApproval";

/** Placeholder hook for server-side permission evaluation / approval creation. */
export function useEvaluateInteractivePermission() {
  const { approvals } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: EvaluateInteractivePermissionInput) => approvals.evaluatePermission(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: approvalsQueryKeys.all });
    },
  });
}
