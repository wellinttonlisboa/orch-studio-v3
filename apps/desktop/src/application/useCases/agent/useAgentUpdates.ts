import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { detectedAgentsKey } from "@/application/useCases/useDetectedAgents";
import { type AgentUpdates, isUpdating } from "@/domain/agent/agentUpdate";

const BUSY_MS = 1_000;
const CALM_MS = 10 * 60_000;

const versionsOf = (own: AgentUpdates | undefined) =>
  own?.agents.map(({ kind, installed }) => `${kind} ${installed}`).join();

/** How the versions of the installed CLIs stand, and what updates them. */
export function useAgentUpdates() {
  const { agent } = useGateways();
  const client = useQueryClient();
  const queryKey = ["agent-updates", agent.kind];
  /** What was detected before has the old version. */
  const noted = (fresh: AgentUpdates) => {
    const before = versionsOf(client.getQueryData<AgentUpdates>(queryKey));
    if (before !== undefined && before !== versionsOf(fresh)) {
      void client.invalidateQueries({ queryKey: detectedAgentsKey(agent.kind) });
    }
    return fresh;
  };
  const updates = useQuery({
    queryKey,
    queryFn: async () => noted(await agent.getAgentUpdates()),
    staleTime: BUSY_MS,
    refetchInterval: ({ state }) => (state.data?.agents.some(isUpdating) ? BUSY_MS : CALM_MS),
  });
  const onSuccess = (fresh: AgentUpdates) => {
    client.setQueryData(queryKey, noted(fresh));
  };
  return {
    updates,
    check: useMutation({ mutationFn: () => agent.checkAgentUpdates(), onSuccess }),
    ask: useMutation({
      mutationFn: async (kinds: string[]) => {
        for (const kind of kinds.slice(0, -1)) {
          await agent.askAgentUpdate(kind);
        }
        return agent.askAgentUpdate(kinds.at(-1) ?? "");
      },
      onSuccess,
    }),
    giveUp: useMutation({
      mutationFn: (kind: string) => agent.giveUpAgentUpdate(kind),
      onSuccess,
    }),
  };
}
