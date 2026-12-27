import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

const JUST_ENDED_MS = 5_000;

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
      if (data?.status !== "idle") {
        return false;
      }
      // The next message is on its way to the agent, or it is asked for what it learned.
      const justEnded = Date.now() - data.updatedAtUnixMs < JUST_ENDED_MS;
      return data.queue.length > 0 || justEnded ? 700 : false;
    },
  });
}
