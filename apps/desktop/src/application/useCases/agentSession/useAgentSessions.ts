import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useAgentSessions(projectId: string | null) {
  const { agentSession } = useGateways();
  return useQuery({
    queryKey: ["agent-sessions", projectId, agentSession.kind],
    enabled: Boolean(projectId),
    queryFn: () => agentSession.listAgentSessions(projectId as string),
    refetchInterval: (query) => (query.state.data?.some((own) => own.run) ? 2_000 : false),
  });
}
