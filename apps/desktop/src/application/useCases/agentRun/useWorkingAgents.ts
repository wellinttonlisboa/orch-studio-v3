import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { useGateways } from "@/application/gateways";
import { useFollowActivity } from "@/application/useCases/agentRun/useFollowActivity";

/** Agents that work now, in every project. */
export function useWorkingAgents(enabled: boolean) {
  const { agentRun } = useGateways();
  const client = useQueryClient();
  const key = ["agent-run", "working"] as const;
  useFollowActivity(enabled);
  useEffect(() => {
    if (!enabled) {
      return;
    }
    return agentRun.subscribeActivity?.((agents) => {
      client.setQueryData(["agent-run", "working"], agents);
    });
  }, [agentRun, client, enabled]);
  return useQuery({
    queryKey: key,
    enabled,
    staleTime: 0,
    queryFn: () => agentRun.listWorkingAgents(),
  });
}
