import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Agents that work now, in every project. */
export function useWorkingAgents(enabled: boolean) {
  const { agentRun } = useGateways();
  return useQuery({
    queryKey: ["agent-run", "working"],
    enabled,
    staleTime: 0,
    refetchInterval: 2_000,
    refetchIntervalInBackground: true,
    queryFn: () => agentRun.listWorkingAgents(),
  });
}
