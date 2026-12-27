import { useMemo } from "react";
import { useAgentSession } from "@/application/useCases/agentSession/useAgentSession";
import type { TerminalPlace } from "@/domain/terminal/terminal";

/** Where the person is in the app. */
export type Whereabouts = {
  projectId: string | null;
  cardId: string | null;
  sessionId: string | null;
};

/** Folders where a terminal may open, the closest to the person first. */
export function useTerminalPlaces({ projectId, cardId, sessionId }: Whereabouts): TerminalPlace[] {
  const session = useAgentSession(projectId, sessionId).data;
  const copied = Boolean(session?.copyBranch);
  return useMemo(() => {
    const places: TerminalPlace[] = [];
    if (projectId && cardId) {
      places.push({ type: "card", projectId, cardId });
    }
    if (projectId && sessionId && copied) {
      places.push({ type: "conversation", projectId, sessionId });
    }
    if (projectId) {
      places.push({ type: "project", projectId });
    }
    return [...places, { type: "home" }];
  }, [cardId, copied, projectId, sessionId]);
}
