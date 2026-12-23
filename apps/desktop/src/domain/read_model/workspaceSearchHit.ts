export type WorkspaceSearchHitKind = "card" | "sprint" | "knowledge" | "skill";

export type WorkspaceSearchHit = {
  projectId: string;
  entityId: string;
  kind: WorkspaceSearchHitKind;
  title: string;
  snippet: string;
  updatedAtUnixMs: number;
};
