import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";
import { titleOfMessage } from "@/domain/agentSession/agentSession";
import type { NewMessage } from "@/domain/agentSession/attachment";

type Started = { message: NewMessage; agent: SessionAgent; separateCopy: boolean };

/** Begins a conversation with its first message, which also names it. */
export function useStartAgentSession(projectId: string) {
  const { agentSession } = useGateways();
  const client = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: async ({ message, agent, separateCopy }: Started) => {
      const { id } = await agentSession.createAgentSession(
        projectId,
        titleOfMessage(message.content),
        agent,
        separateCopy,
      );
      try {
        return await agentSession.sendAgentSessionMessage(projectId, id, message, agent);
      } catch (error) {
        // An empty conversation would stay in the list; the message is still in the composer.
        await agentSession.deleteAgentSession(projectId, id).catch(() => undefined);
        throw error;
      }
    },
    onSuccess: (session) => {
      client.setQueryData(["agent-session", projectId, session.id], session);
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
  });
}
