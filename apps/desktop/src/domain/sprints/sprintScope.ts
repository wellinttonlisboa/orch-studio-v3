/** Sprint scope: single project or cross-workspace global. */
export type SprintScope = "project" | "global";

export function parseSprintScope(raw: string): SprintScope | null {
  if (raw === "project" || raw === "global") {
    return raw;
  }
  return null;
}
