import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { approvalsQueryKeys } from "@/application/useCases/approvals/approvalsQueryKeys";

export function usePendingApprovalsCount(projectId: string | null) {
  const { approvals } = useGateways();
  return useQuery({
    queryKey: approvalsQueryKeys.pendingCount(projectId),
    queryFn: async () => {
      const items = await approvals.listApprovals({
        projectId: projectId ?? undefined,
        status: "pending",
      });
      return items.length;
    },
    enabled: Boolean(projectId),
    refetchInterval: 30_000,
  });
}
