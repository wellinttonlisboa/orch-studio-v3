import { useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { useGateways } from "@/application/gateways";
import { approvalsQueryKeys } from "@/application/useCases/approvals/approvalsQueryKeys";

/** Subscribes to approval SSE and invalidates approval queries on changes. */
export function useApprovalsSse() {
  const { approvals } = useGateways();
  const queryClient = useQueryClient();

  useEffect(() => {
    const unsubscribe = approvals.subscribeApprovalEvents(() => {
      void queryClient.invalidateQueries({ queryKey: approvalsQueryKeys.all });
    });
    return unsubscribe;
  }, [approvals, queryClient]);
}
