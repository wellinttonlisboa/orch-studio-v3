import type { WorkOverview } from "@/domain/overview/workOverview";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";

/** Whether something was already done with the app, in any project. */
export function hasWork(
  work: WorkOverview,
  projects: ProjectHubEntry[],
  conversations: number,
): boolean {
  return (
    conversations > 0 ||
    work.completedToday + work.failedToday > 0 ||
    work.deliveredAtUnixMs.length > 0 ||
    work.proposals.length > 0 ||
    projects.some(({ counts }) => counts.activeCards > 0 || counts.activeAgentSessions > 0)
  );
}
