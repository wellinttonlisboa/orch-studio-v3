import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { useGateways } from "@/application/gateways";
import { type AgentRunOutput, followAgentRun } from "@/domain/agentRun/agentRun";

/** What a run that is still going has done, kept up to date. */
export function useLiveRunOutput(projectId: string | null, runId: string | null) {
  const { agentRun } = useGateways();
  const client = useQueryClient();
  const key = ["agent-run", "live-output", projectId, runId] as const;
  useEffect(() => {
    if (!projectId || !runId) {
      return;
    }
    const liveKey = ["agent-run", "live-output", projectId, runId] as const;
    return agentRun.subscribeRunEvents(projectId, runId, (event) => {
      client.setQueryData<AgentRunOutput>(liveKey, (known) => {
        const next = followAgentRun(known ?? null, [event]);
        return next ?? known;
      });
      void client.invalidateQueries({ queryKey: liveKey });
    });
  }, [agentRun, client, projectId, runId]);
  return useQuery({
    queryKey: key,
    enabled: Boolean(projectId && runId),
    queryFn: () => agentRun.getRunOutput(projectId as string, runId as string),
    refetchInterval: 2_000,
  });
}
