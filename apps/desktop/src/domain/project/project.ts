import type { ProjectIcon } from "@/domain/project/projectIcon";

/** Catalog kind for a registered project. */
export type ProjectKind = "repository" | "standalone_rag";

/** Lightweight readiness for list rendering. */
export type ProjectHealthStatus = "ready" | "needs_setup";

/** Registered project summary. */
export interface Project {
  /** Stable project id. */
  id: string;
  /** User-visible name. */
  displayName: string;
  /** Absolute or user-relative workspace root. */
  path: string;
  /** Favorite flag. */
  favorite: boolean;
  /** Last activation timestamp (RFC3339 UTC). */
  lastOpenedAt?: string;
  /** Stack tags for filters (e.g. `rust`, `typescript`). */
  stackTags: string[];
  /** Catalog kind. */
  kind: ProjectKind;
  /** Cached setup readiness. */
  healthStatus: ProjectHealthStatus;
  /** The icon that the person chose. */
  icon: ProjectIcon | null;
  /** When it was put away. */
  archivedAtUnixMs: number | null;
}

/** The pinned ones first, each group by name. */
export function inOrder<Own extends { favorite: boolean; displayName: string }>(
  projects: Own[],
): Own[] {
  return projects.toSorted(
    (left, right) =>
      Number(right.favorite) - Number(left.favorite) ||
      left.displayName.localeCompare(right.displayName),
  );
}
