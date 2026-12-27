import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { sessionDurableQueryKeys } from "@/application/useCases/sessionDurable/sessionDurableQueryKeys";
import type { AgentSession } from "@/domain/agentSession/agentSession";

const WHILE_WORKING_MS = 5_000;

/** What a conversation did in its copy of the project, and how to end the copy. */
export function useSessionCopy(session: AgentSession) {
  const { agentSession, sessionDurable } = useGateways();
  const client = useQueryClient();
  const { id, projectId } = session;
  // Another run, or none, is a reason to look again.
  const queryKey = ["agent-session-copy", id, session.run?.id ?? null];
  const changes = useQuery({
    queryKey,
    enabled: session.copyBranch !== null,
    refetchInterval: session.run ? WHILE_WORKING_MS : false,
    queryFn: () => agentSession.getCopyChanges(id),
  });
  const close = useMutation({
    meta: { announceFailure: true },
    mutationFn: (bring: boolean) => agentSession.closeCopy(id, bring),
    onSuccess: () =>
      Promise.all([
        client.invalidateQueries({ queryKey: ["agent-session", projectId, id] }),
        client.invalidateQueries({ queryKey: ["agent-sessions", projectId] }),
        client.invalidateQueries({
          queryKey: sessionDurableQueryKeys.checkpoints(id, sessionDurable.kind),
        }),
        client.invalidateQueries({ queryKey: ["git-status", projectId] }),
      ]),
  });
  return { changes, close };
}
