import type { ChildCard, ChildCardStatus } from "@/domain/initiative/childCard";
import type { ChildCardDto } from "@/infrastructure/generated/bindings";

function statusOf(value: string): ChildCardStatus {
  if (value === "implementing" || value === "testing" || value === "done" || value === "stopped") {
    return value;
  }
  return "waiting";
}

/** Maps a child card DTO to the domain. */
export function mapChildCard(dto: ChildCardDto): ChildCard {
  return {
    projectId: dto.project_id,
    cardId: dto.card_id ?? null,
    title: dto.title,
    wave: dto.wave,
    producer: dto.producer,
    dependsOn: dto.depends_on,
    status: statusOf(dto.status),
    worktreePath: dto.worktree_path ?? null,
    branch: dto.branch ?? null,
    runId: dto.run_id ?? null,
  };
}
