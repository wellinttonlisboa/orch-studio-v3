import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useAgentSession(projectId: string | null, sessionId: string | null) {
  const { agentSession } = useGateways();
  return useQuery({
    queryKey: ["agent-session", projectId, sessionId],
    enabled: projectId !== null && sessionId !== null,
    queryFn: () => agentSession.getAgentSession(projectId as string, sessionId as string),
    refetchInterval: ({ state: { data } }) => {
      if (data?.run) {
        return 2_000;
      }
      // The next message is on its way to the agent.
      return data?.status === "idle" && data.queue.length > 0 ? 700 : false;
    },
  });
}
