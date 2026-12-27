import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useAgentSession(projectId: string, sessionId: string) {
  const { agentSession } = useGateways();
  return useQuery({
    queryKey: ["agent-session", projectId, sessionId],
    queryFn: () => agentSession.getAgentSession(projectId, sessionId),
    refetchInterval: (query) => (query.state.data?.run ? 2_000 : false),
  });
}
