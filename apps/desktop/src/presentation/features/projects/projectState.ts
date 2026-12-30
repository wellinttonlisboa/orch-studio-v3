import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import type { ProjectStanding } from "@/domain/project/projectStanding";

export type ProjectState = {
  kind: "waiting" | "working" | "notPrepared" | "problems" | "health" | "fine";
  count: number;
};

/** What matters most about a project now. */
export function projectState(entry: ProjectHubEntry, standing: ProjectStanding): ProjectState {
  if (standing.waiting.length > 0) {
    return { kind: "waiting", count: standing.waiting.length };
  }
  if (standing.working.length > 0) {
    return { kind: "working", count: standing.working.length };
  }
  if (!entry.layout.initialized) {
    return { kind: "notPrepared", count: 0 };
  }
  const problems = entry.doctor.failCount + entry.doctor.warnCount;
  return problems > 0 ? { kind: "problems", count: problems } : { kind: "fine", count: 0 };
}
