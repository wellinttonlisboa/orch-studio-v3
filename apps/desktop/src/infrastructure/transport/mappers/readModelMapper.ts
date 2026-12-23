import type { ReadModelStatus } from "@/domain/read_model/readModelStatus";
import type {
  WorkspaceSearchHit,
  WorkspaceSearchHitKind,
} from "@/domain/read_model/workspaceSearchHit";
import type {
  ReadModelStatusDto,
  WorkspaceSearchHitDto,
} from "@/infrastructure/generated/bindings";

function mapSearchHitKind(raw: string): WorkspaceSearchHitKind {
  if (raw === "card" || raw === "sprint" || raw === "knowledge" || raw === "skill") {
    return raw;
  }
  return "knowledge";
}

export function mapReadModelStatus(dto: ReadModelStatusDto): ReadModelStatus {
  return {
    schemaVersion: dto.schema_version,
    lastRebuiltUnixMs: dto.last_rebuilt_unix_ms ?? null,
    projectCount: dto.project_count,
    cardCount: dto.card_count,
    sprintCount: dto.sprint_count,
    knowledgeCount: dto.knowledge_count,
    skillCount: dto.skill_count,
  };
}

export function mapWorkspaceSearchHit(dto: WorkspaceSearchHitDto): WorkspaceSearchHit {
  return {
    projectId: dto.project_id,
    entityId: dto.entity_id,
    kind: mapSearchHitKind(dto.kind),
    title: dto.title,
    snippet: dto.snippet,
    updatedAtUnixMs: dto.updated_at_unix_ms,
  };
}
