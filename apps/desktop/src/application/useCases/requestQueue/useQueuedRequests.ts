import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { useFollowActivity } from "@/application/useCases/agentRun/useFollowActivity";

/** Requests that wait for a plan. */
export function useQueuedRequests() {
  const { requestQueue } = useGateways();
  useFollowActivity(true);
  return useQuery({
    queryKey: ["request-queue", requestQueue.kind],
    queryFn: () => requestQueue.listQueued(),
    refetchInterval: 5_000,
  });
}
