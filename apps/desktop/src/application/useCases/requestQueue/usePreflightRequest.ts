import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { RequestWorkType } from "@/domain/requestQueue/queuedRequest";

/** Whether a request of this work type can start in the project. */
export function usePreflightRequest(
  projectId: string | null,
  workType: RequestWorkType,
  enabled: boolean,
) {
  const { requestQueue } = useGateways();
  return useQuery({
    queryKey: ["request-queue", "preflight", requestQueue.kind, projectId, workType],
    enabled: enabled && Boolean(projectId),
    queryFn: () => requestQueue.preflight(projectId as string, workType),
  });
}
