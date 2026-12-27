/** Everything that comes from the memory of a project. */
export const knowledgeQueryKeys = {
  memories: (projectId: string | null) => ["memories", projectId] as const,
  documents: (projectId: string | null) => ["knowledgeDocuments", projectId] as const,
  searches: (projectId: string | null) => ["knowledgeSearch", projectId] as const,
  settings: ["settings", "memory"] as const,
};
