import type { TransportKind } from "@/application/ports/systemGateway";

export const settingsQueryKeys = {
  conversations: ["settings", "conversations"] as const,
  conversationsOf: (projectId: string | null, kind: TransportKind) =>
    [...settingsQueryKeys.conversations, projectId, kind] as const,
  git: ["settings", "git"] as const,
  gitOf: (projectId: string | null, kind: TransportKind) =>
    [...settingsQueryKeys.git, projectId, kind] as const,
  attention: (kind: TransportKind) => ["settings", "attentionShortcuts", kind] as const,
  newProjects: (kind: TransportKind) => ["settings", "newProjects", kind] as const,
  projectOverrides: ["settings", "projectOverrides"] as const,
};
