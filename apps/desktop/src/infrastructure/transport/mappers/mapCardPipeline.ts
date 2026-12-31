import type {
  CardPipeline,
  CardPipelineAttempt,
  CardPipelineStep,
} from "@/domain/board/cardPipeline";
import { isPipelineStep, isPipelineStepStatus } from "@/domain/board/cardPipeline";
import type { CardPipelineDto, CardPipelineStepDto } from "@/infrastructure/generated/bindings";
import { mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";
import { mapNextCardActivity } from "@/infrastructure/transport/mappers/mapNextCardActivity";

function mapAttempt(dto: CardPipelineStepDto["attempts"][number]): CardPipelineAttempt {
  return {
    reason: dto.reason,
    durationMs: dto.duration_ms,
    retried: dto.retried,
  };
}

function mapStep(dto: CardPipelineStepDto): CardPipelineStep {
  if (!isPipelineStep(dto.step) || !isPipelineStepStatus(dto.status)) {
    throw new Error("Invalid pipeline step on wire DTO");
  }
  return {
    step: dto.step,
    status: dto.status,
    actor: dto.actor ?? null,
    durationMs: dto.duration_ms ?? null,
    attempts: dto.attempts.map(mapAttempt),
    humanGate: dto.human_gate,
  };
}

/** Maps the Stage pipeline wire payload onto the domain read model. */
export function mapCardPipeline(dto: CardPipelineDto): CardPipeline {
  const current = dto.current && isPipelineStep(dto.current) ? dto.current : null;
  return {
    card: mapBoardCard(dto),
    steps: dto.steps.map(mapStep),
    completed: dto.completed,
    totalDurationMs: dto.total_duration_ms,
    current,
    nextActivity: mapNextCardActivity(dto.next_activity),
  };
}
