import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Requests that wait for a plan. */
export function useQueuedRequests() {
  const { requestQueue } = useGateways();
  return useQuery({
    queryKey: ["request-queue", requestQueue.kind],
    queryFn: () => requestQueue.listQueued(),
    refetchInterval: 5_000,
  });
}
