import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Starts a queued request now, or takes it out of the queue. */
export function useQueuedRequestActions() {
  const { requestQueue } = useGateways();
  const client = useQueryClient();
  const refresh = () => {
    void client.invalidateQueries({ queryKey: ["request-queue"] });
    void client.invalidateQueries({ queryKey: ["agent-run", "working"] });
  };
  const runNow = useMutation({
    meta: { announceFailure: true },
    mutationFn: (id: string) => requestQueue.runNow(id),
    onSuccess: refresh,
  });
  const cancel = useMutation({
    meta: { announceFailure: true },
    mutationFn: (id: string) => requestQueue.cancel(id),
    onSuccess: refresh,
  });
  return { runNow, cancel };
}
