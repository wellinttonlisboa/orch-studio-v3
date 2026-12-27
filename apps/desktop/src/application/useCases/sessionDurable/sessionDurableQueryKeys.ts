export const sessionDurableQueryKeys = {
  checkpoints: (sessionId: string | null, kind: string) =>
    ["session-durable", "checkpoints", sessionId, kind] as const,
  sideChat: (sessionId: string | null, kind: string) =>
    ["session-durable", "side-chat", sessionId, kind] as const,
};
