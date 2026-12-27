import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";

export type ProjectHubFilterId = "all" | "initialized" | "needs_attention";

export type ProjectHubViewMode = "cards" | "list";

function matchesSearch(entry: ProjectHubEntry, needle: string): boolean {
  const q = needle.trim().toLowerCase();
  if (!q) {
    return true;
  }
  return (
    entry.displayName.toLowerCase().includes(q) ||
    entry.id.toLowerCase().includes(q) ||
    entry.path.toLowerCase().includes(q) ||
    entry.shortPath.toLowerCase().includes(q)
  );
}

function matchesFilter(entry: ProjectHubEntry, filterId: ProjectHubFilterId): boolean {
  switch (filterId) {
    case "all":
      return true;
    case "initialized":
      return entry.layout.initialized;
    case "needs_attention":
      return entry.needsAttention;
    default:
      return true;
  }
}

/** Filters hub entries client-side for search + tab filters. */
export function filterProjectHub(
  entries: ProjectHubEntry[],
  state: { search: string; filterId: ProjectHubFilterId },
): ProjectHubEntry[] {
  return entries.filter(
    (entry) => matchesSearch(entry, state.search) && matchesFilter(entry, state.filterId),
  );
}
