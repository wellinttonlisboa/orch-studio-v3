import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { approvalsQueryKeys } from "@/application/useCases/approvals/approvalsQueryKeys";
import type { InteractiveApprovalStatus } from "@/domain/permissions/interactiveApproval";

export function useListInteractiveApprovals(options?: {
  projectId?: string | null;
  status?: InteractiveApprovalStatus;
  enabled?: boolean;
}) {
  const { approvals } = useGateways();
  const projectId = options?.projectId;
  const status = options?.status;
  return useQuery({
    queryKey: approvalsQueryKeys.list(projectId, status),
    queryFn: () =>
      approvals.listApprovals({
        projectId: projectId ?? undefined,
        status,
      }),
    enabled: options?.enabled ?? true,
  });
}
