import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";

/** Another agent that works in the folder of a project, and may change what this one reads. */
export function useAgentInProject(projectId: string, sessionId: string | null, watch: boolean) {
  const working = useWorkingAgents(watch).data;
  const other = working?.find(
    (own) =>
      own.inProjectFolder &&
      own.projectId === projectId &&
      (sessionId === null || own.conversationId !== sessionId),
  );
  return (watch && other) || null;
}
