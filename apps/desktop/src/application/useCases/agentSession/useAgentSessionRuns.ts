import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Runs of a conversation that ended, newest first. */
export function useAgentSessionRuns(projectId: string, sessionId: string) {
  const { agentSession } = useGateways();
  return useQuery({
    queryKey: ["agent-session-runs", projectId, sessionId],
    queryFn: () => agentSession.listRuns(projectId, sessionId),
  });
}
