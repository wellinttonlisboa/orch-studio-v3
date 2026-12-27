import type { QueryClient } from "@tanstack/react-query";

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
    ].map((queryKey) => client.invalidateQueries({ queryKey })),
  );
}
