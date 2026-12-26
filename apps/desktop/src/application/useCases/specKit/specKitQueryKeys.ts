export const specKitQueryKeys = {
  artifacts: (projectId: string, cardId: string, kind: string) =>
    ["spec-kit", "artifacts", projectId, cardId, kind] as const,
  artifact: (projectId: string, cardId: string, relativePath: string, kind: string) =>
    ["spec-kit", "artifact", projectId, cardId, relativePath, kind] as const,
  analyze: (projectId: string, cardId: string, kind: string) =>
    ["spec-kit", "analyze", projectId, cardId, kind] as const,
};
