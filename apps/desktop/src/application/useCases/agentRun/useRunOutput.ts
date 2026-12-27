import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** All that a run that ended did. Without an id nothing is read. */
export function useRunOutput(projectId: string, runId: string | null) {
  const { agentRun } = useGateways();
  return useQuery({
    queryKey: ["agent-run", "output", projectId, runId],
    enabled: runId !== null,
    // A run that ended does not change.
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: () => agentRun.getRunOutput(projectId, runId as string),
  });
}
