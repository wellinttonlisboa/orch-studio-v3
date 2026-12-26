export const approvalsQueryKeys = {
  all: ["approvals"] as const,
  list: (projectId: string | null | undefined, status?: string) =>
    [...approvalsQueryKeys.all, "list", projectId ?? "all", status ?? "all"] as const,
  pendingCount: (projectId: string | null | undefined) =>
    [...approvalsQueryKeys.all, "pending-count", projectId ?? "all"] as const,
};
