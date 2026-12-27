import type { MergeRequestSearch } from "@/domain/mergeRequest/mergeRequestSearch";

/** Everything of a project is under its id. */
export const mergeRequestQueryKeys = {
  project: (projectId: string | null) => ["mergeRequests", projectId] as const,
  host: (projectId: string | null) => ["mergeRequests", projectId, "host"] as const,
  list: (projectId: string, search: MergeRequestSearch) =>
    ["mergeRequests", projectId, "list", search] as const,
  one: (projectId: string, number: number) => ["mergeRequests", projectId, "one", number] as const,
  code: (projectId: string, number: number) =>
    ["mergeRequests", projectId, "one", number, "code"] as const,
  ofCard: (projectId: string, cardId: string) =>
    ["mergeRequests", projectId, "card", cardId] as const,
  changes: (projectId: string, cardId: string) =>
    ["mergeRequests", projectId, "card", cardId, "changes"] as const,
  change: (projectId: string, cardId: string, path: string) =>
    ["mergeRequests", projectId, "card", cardId, "changes", path] as const,
};
