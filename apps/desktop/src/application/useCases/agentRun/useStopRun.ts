import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Stops a run of a card or of a conversation. */
export function useStopRun() {
  const { agentRun } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ projectId, runId }: { projectId: string; runId: string }) => {
      if (!agentRun.stopRun) {
        return Promise.reject(new Error("stopRun"));
      }
      return agentRun.stopRun(projectId, runId);
    },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["agent-run", "working"] });
    },
  });
}
