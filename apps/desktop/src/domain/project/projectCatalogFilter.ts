import type { Project, ProjectHealthStatus, ProjectKind } from "@/domain/project/project";

export type ProjectCatalogViewMode = "cards" | "list" | "compact";

export type ProjectCatalogFilterId =
  "all" | "favorites" | "recent" | "needs_setup" | "repository" | "standalone_rag";

export interface ProjectCatalogFilterState {
  search: string;
  filterId: ProjectCatalogFilterId;
  stackTag: string | null;
}

const RECENT_LIMIT = 40;

function matchesSearch(project: Project, needle: string): boolean {
  const q = needle.trim().toLowerCase();
  if (!q) {
    return true;
  }
  if (project.displayName.toLowerCase().includes(q)) {
    return true;
  }
  if (project.id.toLowerCase().includes(q)) {
    return true;
  }
  if (project.path.toLowerCase().includes(q)) {
    return true;
  }
  return project.stackTags.some((tag) => tag.toLowerCase().includes(q));
}

function matchesFilter(
  project: Project,
  filterId: ProjectCatalogFilterId,
  recentIds: Set<string>,
): boolean {
  switch (filterId) {
    case "all":
      return true;
    case "favorites":
      return project.favorite;
    case "recent":
      return recentIds.has(project.id);
    case "needs_setup":
      return project.healthStatus === "needs_setup";
    case "repository":
      return project.kind === "repository";
    case "standalone_rag":
      return project.kind === "standalone_rag";
    default:
      return true;
  }
}

/** Returns project ids considered "recent" by last opened timestamp. */
export function buildRecentProjectIdSet(projects: Project[]): Set<string> {
  const sorted = [...projects]
    .filter((p) => p.lastOpenedAt)
    .sort((a, b) => (b.lastOpenedAt ?? "").localeCompare(a.lastOpenedAt ?? ""));
  return new Set(sorted.slice(0, RECENT_LIMIT).map((p) => p.id));
}

/** Filters the full catalog in O(n) without extra I/O. */
export function filterProjectCatalog(
  projects: Project[],
  state: ProjectCatalogFilterState,
): Project[] {
  const recentIds = buildRecentProjectIdSet(projects);
  return projects.filter((project) => {
    if (!matchesSearch(project, state.search)) {
      return false;
    }
    if (state.stackTag && !project.stackTags.includes(state.stackTag)) {
      return false;
    }
    return matchesFilter(project, state.filterId, recentIds);
  });
}

/** Unique stack tags across the registry, sorted. */
export function collectStackTags(projects: Project[]): string[] {
  const tags = new Set<string>();
  for (const project of projects) {
    for (const tag of project.stackTags) {
      tags.add(tag);
    }
  }
  return [...tags].sort((a, b) => a.localeCompare(b));
}

export function healthAccentClass(status: ProjectHealthStatus): string {
  return status === "ready"
    ? "border-l-project-ready-accent"
    : "border-l-project-needs-setup-accent";
}

export function kindLabelKey(kind: ProjectKind): string {
  return kind === "standalone_rag"
    ? "projects.catalog.kind.standaloneRag"
    : "projects.catalog.kind.repository";
}
