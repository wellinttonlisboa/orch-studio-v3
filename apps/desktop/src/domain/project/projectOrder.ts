import type { ProjectRow } from "@/domain/project/projectRow";

export const PROJECT_ORDERS = ["opened", "name", "waiting", "cards"] as const;

/** What comes first in the page of the projects. */
export type ProjectOrder = (typeof PROJECT_ORDERS)[number];

/** When a project was opened for the last time, or zero. */
export function openedAtOf({ project }: ProjectRow): number {
  return Date.parse(project.lastOpenedAt ?? "") || 0;
}

const WEIGHT: Record<ProjectOrder, (row: ProjectRow) => number> = {
  opened: openedAtOf,
  name: () => 0,
  waiting: ({ standing }) => standing.waiting.length,
  cards: ({ entry }) => entry.counts.activeCards,
};

/** The pinned ones first, then what the person asked for, then by name. */
export function orderProjects(rows: ProjectRow[], order: ProjectOrder): ProjectRow[] {
  const weight = WEIGHT[order];
  return rows.toSorted(
    (left, right) =>
      Number(right.project.favorite) - Number(left.project.favorite) ||
      weight(right) - weight(left) ||
      left.project.displayName.localeCompare(right.project.displayName),
  );
}
