import type { BoardCard } from "@/domain/board/card";
import type { CardReconcile } from "@/domain/board/cardReconcile";
import type { CardDto, CardReconcileDto } from "@/infrastructure/generated/bindings";
import { mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";
import { mapNextCardActivity } from "@/infrastructure/transport/mappers/mapNextCardActivity";

export function mapCardReconcile(dto: CardReconcileDto): CardReconcile {
  return {
    stage: dto.stage,
    activeStages: dto.active_stages,
    skippedStages: dto.skipped_stages,
    hasSpec: dto.has_spec,
    hasPlan: dto.has_plan,
    hasTasks: dto.has_tasks,
    hasPrompts: dto.has_prompts,
    pendingGate: dto.pending_gate ?? null,
    nextActivity: mapNextCardActivity(dto.next_activity),
  };
}

export function mapApprovedCard(dto: CardDto): BoardCard {
  return mapBoardCard(dto);
}
