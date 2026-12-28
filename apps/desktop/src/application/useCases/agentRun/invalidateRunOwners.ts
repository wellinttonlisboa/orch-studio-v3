import type { QueryClient } from "@tanstack/react-query";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

/** Reads again what shows the runs of a project: its cards, conversations, and what waits. */
export async function invalidateRunOwners(client: QueryClient, projectId: string): Promise<void> {
  await Promise.all(
    [
      ["cardOrchestration", "liveRun", projectId],
      ["cardOrchestration", "runs", projectId],
      ["agent-sessions", projectId],
      ["agent-session", projectId],
      ["agent-session-runs", projectId],
      ["project-attention", projectId],
      ["attention"],
      // An agent may tell what it learned.
      knowledgeQueryKeys.proposals(projectId),
      knowledgeQueryKeys.memories(projectId),
    ].map((queryKey) => client.invalidateQueries({ queryKey })),
  );
}
