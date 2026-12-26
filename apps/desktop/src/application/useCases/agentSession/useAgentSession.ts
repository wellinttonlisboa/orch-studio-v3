import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { AgentSession } from "@/domain/agentSession/agentSession";

export function useAgentSession(
  projectId: string | null,
  sessionId: string | null,
  initialData?: AgentSession,
) {
  const { agentSession } = useGateways();

  return useQuery({
    queryKey: ["agent-session", projectId, sessionId, agentSession.kind],
    enabled: Boolean(projectId && sessionId),
    queryFn: () => agentSession.getAgentSession(projectId as string, sessionId as string),
    initialData,
    refetchInterval: (query) => (query.state.data?.status === "running" ? 2000 : false),
  });
}
