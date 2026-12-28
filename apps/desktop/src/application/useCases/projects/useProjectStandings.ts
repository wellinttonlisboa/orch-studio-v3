import { useMemo } from "react";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";
import type { ProjectStanding } from "@/domain/project/projectStanding";

const QUIET: ProjectStanding = { waiting: [], working: [] };

/** What happens in each project: what waits for the person, and who works. */
export function useProjectStandings(enabled = true): (projectId: string) => ProjectStanding {
  const items = useAttentionFeed().data;
  const agents = useWorkingAgents(enabled).data;
  return useMemo(() => {
    const all = new Map<string, ProjectStanding>();
    const of = (projectId: string) => {
      const own = all.get(projectId) ?? { waiting: [], working: [] };
      all.set(projectId, own);
      return own;
    };
    const waiting = (items ?? []).filter((own) => own.acknowledgedAtUnixMs === null);
    for (const item of waiting.toSorted((a, b) => b.createdAtUnixMs - a.createdAtUnixMs)) {
      of(item.projectId).waiting.push(item);
    }
    for (const agent of agents ?? []) {
      of(agent.projectId).working.push(agent);
    }
    return (projectId) => all.get(projectId) ?? QUIET;
  }, [agents, items]);
}
