import { useAgentSessions } from "@/application/useCases/agentSession/useAgentSessions";
import { useWorkOverview } from "@/application/useCases/overview/useWorkOverview";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { hasWork } from "@/domain/overview/projectBeginning";

/** Whether something was already done with the app. Undefined while it is not known. */
export function useHasWork(projectId: string): boolean | undefined {
  const work = useWorkOverview(projectId);
  const projects = useProjectsHub();
  const conversations = useAgentSessions(projectId);
  if (work.isError || projects.isError || conversations.isError) {
    // Each part says its own error, and none of them is hidden.
    return true;
  }
  return work.data && projects.data && conversations.data
    ? hasWork(work.data, projects.data, conversations.data.length)
    : undefined;
}
