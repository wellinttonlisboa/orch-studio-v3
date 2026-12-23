/** Sprint lifecycle status. */
export type SprintStatus = "planned" | "active" | "completed" | "archived";

export const sprintStatuses: SprintStatus[] = ["planned", "active", "completed", "archived"];

export function parseSprintStatus(raw: string): SprintStatus | null {
  if ((sprintStatuses as string[]).includes(raw)) {
    return raw as SprintStatus;
  }
  return null;
}
