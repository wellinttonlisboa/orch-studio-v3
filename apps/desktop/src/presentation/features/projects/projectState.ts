import type { ProjectStanding } from "@/application/useCases/projects/useProjectStandings";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";

export type ProjectState = {
  kind: "waiting" | "working" | "notPrepared" | "problems" | "fine";
  count: number;
};

/** What matters most about a project now. */
export function projectState(entry: ProjectHubEntry, standing: ProjectStanding): ProjectState {
  if (standing.waiting > 0) {
    return { kind: "waiting", count: standing.waiting };
  }
  if (standing.working > 0) {
    return { kind: "working", count: standing.working };
  }
  if (!entry.layout.initialized) {
    return { kind: "notPrepared", count: 0 };
  }
  const problems = entry.doctor.failCount + entry.doctor.warnCount;
  return problems > 0 ? { kind: "problems", count: problems } : { kind: "fine", count: 0 };
}
