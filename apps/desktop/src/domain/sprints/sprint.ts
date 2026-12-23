import type { SprintScope } from "@/domain/sprints/sprintScope";
import type { SprintStatus } from "@/domain/sprints/sprintStatus";

/** Sprint aggregate as used by the desktop app. */
export interface Sprint {
  id: string;
  scope: SprintScope;
  projectId: string | null;
  name: string;
  goal: string;
  startDateUnixMs: number;
  endDateUnixMs: number | null;
  status: SprintStatus;
  linkedCardLinks: string[];
  linkedProjectIds: string[];
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
}
