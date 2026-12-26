import type { AgentSession } from "@/domain/agentSession/agentSession";

/** Resolves the agent session bound to a delivery card, if any (never guesses another session). */
export function findAgentSessionForCard(
  sessions: AgentSession[],
  cardId: string,
  cardTitle?: string,
): AgentSession | null {
  const byId = sessions.find((session) => session.id === cardId);
  if (byId) {
    return byId;
  }
  const byCardToken = sessions.find(
    (session) => session.title.includes(cardId) || session.id.includes(cardId),
  );
  if (byCardToken) {
    return byCardToken;
  }
  if (cardTitle) {
    const normalized = cardTitle.trim().toLowerCase();
    if (normalized) {
      const byTitle = sessions.find((session) => session.title.trim().toLowerCase() === normalized);
      if (byTitle) {
        return byTitle;
      }
    }
  }
  return null;
}
