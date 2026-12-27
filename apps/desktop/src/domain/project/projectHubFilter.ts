import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";

export type ProjectHubViewMode = "cards" | "list";

/** Finds projects by name or by folder. */
export function searchProjectHub(entries: ProjectHubEntry[], words: string): ProjectHubEntry[] {
  const wanted = words.trim().toLowerCase();
  return entries.filter((entry) =>
    [entry.displayName, entry.id, entry.path].some((own) => own.toLowerCase().includes(wanted)),
  );
}
