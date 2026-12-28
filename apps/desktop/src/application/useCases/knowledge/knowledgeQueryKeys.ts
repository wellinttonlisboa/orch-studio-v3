/** Everything that comes from the memory of a project. */
export const knowledgeQueryKeys = {
  memories: (projectId: string | null) => ["memories", projectId] as const,
  proposals: (projectId: string | null) => ["memoryProposals", projectId] as const,
  unanswered: (projectId: string | null) => ["unansweredSearches", projectId] as const,
  documents: (projectId: string | null) => ["knowledgeDocuments", projectId] as const,
  searches: (projectId: string | null) => ["knowledgeSearch", projectId] as const,
  reading: ["subjectReading"] as const,
  settings: ["settings", "memory"] as const,
};
