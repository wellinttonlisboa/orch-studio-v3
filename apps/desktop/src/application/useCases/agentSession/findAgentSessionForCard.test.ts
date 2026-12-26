import { describe, expect, it } from "vitest";
import { findAgentSessionForCard } from "@/application/useCases/agentSession/findAgentSessionForCard";
import type { AgentSession } from "@/domain/agentSession/agentSession";

function session(partial: Partial<AgentSession> & Pick<AgentSession, "id">): AgentSession {
  return {
    projectId: "p1",
    title: "Session",
    providerSlug: "cursor",
    status: "idle",
    messages: [],
    createdAtUnixMs: 0,
    updatedAtUnixMs: 0,
    ...partial,
  };
}

describe("findAgentSessionForCard", () => {
  it("matches session id to card id", () => {
    const sessions = [session({ id: "other" }), session({ id: "card-1", title: "Unrelated" })];
    expect(findAgentSessionForCard(sessions, "card-1")?.id).toBe("card-1");
  });

  it("returns null when no session is associated", () => {
    const sessions = [session({ id: "s1" })];
    expect(findAgentSessionForCard(sessions, "card-9")).toBeNull();
  });
});
