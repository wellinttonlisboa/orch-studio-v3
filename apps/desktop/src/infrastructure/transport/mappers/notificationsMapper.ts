import type { AttentionItem } from "@/domain/notifications/attentionItem";
import type { AttentionItemDto } from "@/infrastructure/generated/bindings";

export function mapAttentionItem(dto: AttentionItemDto): AttentionItem {
  return {
    id: dto.id,
    projectId: dto.project_id,
    cardId: dto.card_id ?? null,
    subjectId: dto.subject_id ?? null,
    kind: dto.kind,
    severity: dto.severity,
    targetRoute: dto.target_route,
    targetTab: dto.target_tab ?? null,
    title: dto.title,
    createdAtUnixMs: dto.created_at_unix_ms,
    acknowledgedAtUnixMs: dto.acknowledged_at_unix_ms ?? null,
  };
}
