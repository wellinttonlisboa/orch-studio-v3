import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateRunOwners } from "@/application/useCases/agentRun/invalidateRunOwners";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import { type QueueChange, withQueueChange } from "@/domain/agentSession/queuedMessage";

/** Changes the messages that wait for the agent. The screen does not wait for the answer. */
export function useChangeMessageQueue(projectId: string, sessionId: string) {
  const { messageQueue } = useGateways();
  const client = useQueryClient();
  const key = ["agent-session", projectId, sessionId];

  return useMutation({
    meta: { announceFailure: true },
    // One at a time, in the order that the person did them.
    scope: { id: `message-queue-${sessionId}` },
    mutationFn: (change: QueueChange) => messageQueue.change(projectId, sessionId, change),
    onMutate: async (change) => {
      await client.cancelQueries({ queryKey: key });
      client.setQueryData<AgentSession>(
        key,
        (own) => own && { ...own, queue: withQueueChange(own.queue, change) },
      );
    },
    onSettled: () => invalidateRunOwners(client, projectId),
  });
}
