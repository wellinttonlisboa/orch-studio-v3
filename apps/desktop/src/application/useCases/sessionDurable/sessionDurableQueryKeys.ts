export const sessionDurableQueryKeys = {
  checkpoints: (sessionId: string | null, kind: string) =>
    ["session-durable", "checkpoints", sessionId, kind] as const,
  sideChat: (sessionId: string | null, kind: string) =>
    ["session-durable", "side-chat", sessionId, kind] as const,
  health: (sessionId: string | null, kind: string) =>
    ["session-durable", "health", sessionId, kind] as const,
  behavior: (sessionId: string | null, kind: string) =>
    ["session-durable", "behavior", sessionId, kind] as const,
};
