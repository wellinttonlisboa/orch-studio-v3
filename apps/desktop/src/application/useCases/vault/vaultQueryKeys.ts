export const vaultQueryKeys = {
  all: ["vault"] as const,
  secrets: (scope: string, projectId: string | null) =>
    [...vaultQueryKeys.all, "secrets", scope, projectId ?? "none"] as const,
  status: () => [...vaultQueryKeys.all, "status"] as const,
};
