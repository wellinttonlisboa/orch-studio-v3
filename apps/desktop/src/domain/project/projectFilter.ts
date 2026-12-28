import { openedAtOf } from "@/domain/project/projectOrder";
import type { ProjectRow } from "@/domain/project/projectRow";

const DAY = 24 * 60 * 60 * 1_000;

export const PROJECT_SITUATIONS = ["waiting", "working", "problems", "notPrepared"] as const;
export type ProjectSituation = (typeof PROJECT_SITUATIONS)[number];

export const GIT_PICKS = ["changed", "otherBranch", "clean"] as const;
export const OPENED_PICKS = ["today", "week", "older"] as const;

/** What a project is picked by. Only the first and the last have fixed values. */
export type ProjectFacet = "git" | "branch" | "stack" | "opened";
export type ProjectPick = { facet: ProjectFacet; value: string };

export type ProjectFilter = {
  words: string;
  situation: ProjectSituation | null;
  picks: ProjectPick[];
};

export const NO_FILTER: ProjectFilter = { words: "", situation: null, picks: [] };

export function isIn(row: ProjectRow, situation: ProjectSituation): boolean {
  const { entry, standing } = row;
  switch (situation) {
    case "waiting":
      return standing.waiting.length > 0;
    case "working":
      return standing.working.length > 0;
    case "problems":
      return entry.layout.initialized && entry.doctor.warnCount + entry.doctor.failCount > 0;
    case "notPrepared":
      return !entry.layout.initialized;
  }
}

export function samePick(left: ProjectPick, right: ProjectPick): boolean {
  return left.facet === right.facet && left.value === right.value;
}

export function fitsPick(row: ProjectRow, { facet, value }: ProjectPick, now: number): boolean {
  const { git, stacks } = row.entry;
  if (facet === "branch") {
    return git.currentBranch === value;
  }
  if (facet === "stack") {
    return stacks.includes(value);
  }
  const age = now - openedAtOf(row);
  switch (value) {
    case "changed":
      return git.hasGit && !git.isClean;
    case "clean":
      return git.hasGit && git.isClean;
    case "otherBranch":
      return Boolean(git.baseBranch && git.currentBranch && git.currentBranch !== git.baseBranch);
    case "today":
      return new Date(openedAtOf(row)).toDateString() === new Date(now).toDateString();
    case "week":
      return age < 7 * DAY;
    case "older":
      return age > 30 * DAY;
    default:
      return false;
  }
}

/** Finds the words in the name, the folder, the branch, and what it is written with. */
function saysWords({ project, entry }: ProjectRow, words: string): boolean {
  const wanted = words.trim().toLowerCase();
  const all = [project.displayName, project.path, entry.git.currentBranch ?? "", ...entry.stacks];
  return all.some((own) => own.toLowerCase().includes(wanted));
}

/** The projects of any situation. Of the picks of a facet one is enough, and every facet counts. */
export function findProjects(
  rows: ProjectRow[],
  { words, picks }: Pick<ProjectFilter, "words" | "picks">,
  now: number,
): ProjectRow[] {
  const facets = [...Map.groupBy(picks, (own) => own.facet).values()];
  return rows.filter(
    (row) =>
      saysWords(row, words) && facets.every((own) => own.some((pick) => fitsPick(row, pick, now))),
  );
}

export type ProjectPickCount = ProjectPick & { count: number };

/** The values that the projects have for a facet, the most common first. */
export function valuesOf(rows: ProjectRow[], facet: "branch" | "stack"): ProjectPickCount[] {
  const counts = new Map<string, number>();
  for (const { entry } of rows) {
    const values = facet === "stack" ? entry.stacks : [entry.git.currentBranch ?? ""];
    for (const value of values.filter(Boolean)) {
      counts.set(value, (counts.get(value) ?? 0) + 1);
    }
  }
  return [...counts]
    .map(([value, count]) => ({ facet, value, count }))
    .toSorted((a, b) => b.count - a.count || a.value.localeCompare(b.value));
}

const MOST_SUGGESTED = 4;

/** What the words may mean: a project, or something to filter by. */
export function suggestFor(rows: ProjectRow[], filter: ProjectFilter) {
  const wanted = filter.words.trim().toLowerCase();
  if (!wanted) {
    return { projects: [], picks: [] };
  }
  const has = (own: string) => own.toLowerCase().includes(wanted);
  const picks = [...valuesOf(rows, "branch"), ...valuesOf(rows, "stack")].filter(
    (own) => has(own.value) && !filter.picks.some((pick) => samePick(pick, own)),
  );
  return {
    projects: rows.filter((row) => has(row.project.displayName)).slice(0, MOST_SUGGESTED),
    picks: picks.slice(0, MOST_SUGGESTED),
  };
}
