import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { AgentSession } from "@/domain/agentSession/agentSession";

const WHILE_WORKING_MS = 5_000;

/** What a conversation did in its copy of the project. Nothing when it has no copy. */
export function useSessionCopyChanges(session: AgentSession | null) {
  const { agentSession } = useGateways();
  const id = session?.copyBranch ? session.id : null;
  return useQuery({
    // Another run, or none, is a reason to look again.
    queryKey: ["agent-session-copy", id, session?.run?.id ?? null],
    enabled: id !== null,
    refetchInterval: session?.run ? WHILE_WORKING_MS : false,
    queryFn: () => agentSession.getCopyChanges(id as string),
  });
}
