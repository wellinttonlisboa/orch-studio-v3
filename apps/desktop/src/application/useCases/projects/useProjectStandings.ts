import { useMemo } from "react";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import { useAttentionFeed } from "@/application/useCases/notifications/useAttentionFeed";

export type ProjectStanding = { waiting: number; working: number };

const QUIET: ProjectStanding = { waiting: 0, working: 0 };

/** What happens in each project: who waits for the person, and who works. */
export function useProjectStandings(enabled = true): (projectId: string) => ProjectStanding {
  const items = useAttentionFeed().data;
  const agents = useWorkingAgents(enabled).data;
  return useMemo(() => {
    const all = new Map<string, ProjectStanding>();
    const add = (projectId: string | null, name: keyof ProjectStanding) => {
      if (projectId) {
        const own = all.get(projectId) ?? QUIET;
        all.set(projectId, { ...own, [name]: own[name] + 1 });
      }
    };
    for (const item of items ?? []) {
      add(item.projectId, "waiting");
    }
    for (const agent of agents ?? []) {
      add(agent.projectId, "working");
    }
    return (projectId) => all.get(projectId) ?? QUIET;
  }, [agents, items]);
}
