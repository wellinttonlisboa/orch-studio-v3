import type { IssueSearch } from "@/domain/issue/issueSearch";

/** Everything of a project is under its id. */
export const issueQueryKeys = {
  project: (projectId: string | null) => ["issues", projectId] as const,
  source: (projectId: string | null) => ["issues", projectId, "source"] as const,
  account: (projectId: string | null) => ["issues", projectId, "account"] as const,
  filters: (projectId: string | null) => ["issues", projectId, "filters"] as const,
  lists: (projectId: string | null) => ["issues", projectId, "list"] as const,
  list: (projectId: string | null, search: IssueSearch) =>
    ["issues", projectId, "list", search] as const,
  one: (projectId: string | null, number: number | null) =>
    ["issues", projectId, "one", number] as const,
  ofCard: (projectId: string, cardId: string) => ["issues", projectId, "card", cardId] as const,
};
