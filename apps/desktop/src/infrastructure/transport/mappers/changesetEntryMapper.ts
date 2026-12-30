import type { ChangesetEntry } from "@/domain/initiative/changesetEntry";
import type { ChangesetEntryDto } from "@/infrastructure/generated/bindings";

/** Maps a changeset entry DTO to the domain. */
export function mapChangesetEntry(dto: ChangesetEntryDto): ChangesetEntry {
  return {
    order: dto.order,
    projectId: dto.project_id,
    cardId: dto.card_id ?? null,
    title: dto.title,
    pullRequest: dto.pull_request ?? null,
    checks: dto.checks,
    additions: dto.additions,
    deletions: dto.deletions,
    mergeAfter: dto.merge_after ?? null,
  };
}
