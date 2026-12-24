/** React Query cache key for a card artifact path. */
export function cardArtifactQueryKey(projectId: string, cardId: string, relativePath: string) {
  return ["card-artifact", projectId, cardId, relativePath] as const;
}
