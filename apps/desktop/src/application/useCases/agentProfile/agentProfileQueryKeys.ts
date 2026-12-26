import type { TransportKind } from "@/application/ports/systemGateway";

export const agentProfileQueryKeys = {
  all: ["agent-profiles"] as const,
  global: (kind: TransportKind) => [...agentProfileQueryKeys.all, "global", kind] as const,
  project: (projectId: string, kind: TransportKind) =>
    [...agentProfileQueryKeys.all, "project", projectId, kind] as const,
  stages: (projectId: string | null, kind: TransportKind) =>
    [...agentProfileQueryKeys.all, "stages", projectId, kind] as const,
  catalog: (kind: TransportKind) => ["provider-model-catalog", kind] as const,
  terminal: (scope: string, projectId: string | null, kind: TransportKind) =>
    [...agentProfileQueryKeys.all, "terminal", scope, projectId, kind] as const,
};
