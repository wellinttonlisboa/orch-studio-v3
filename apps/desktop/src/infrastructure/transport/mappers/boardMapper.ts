import type { Board } from "@/domain/board/board";
import { parseBoardColumn } from "@/domain/board/boardColumn";
import type { BoardProjection } from "@/domain/board/boardProjection";
import type { BoardCard } from "@/domain/board/card";
import type { CardJourney } from "@/domain/board/cardJourney";
import { parseCardJourneyStep, parseCardJourneyStepStatus } from "@/domain/board/cardJourneyStep";
import { parseCardPhase } from "@/domain/board/cardPhase";
import { parseCardSize } from "@/domain/board/cardSize";
import { parseCardStatus } from "@/domain/board/cardStatus";
import { parseCardType } from "@/domain/board/cardType";
import { parseNeedsYouReason } from "@/domain/board/needsYouReason";
import type {
  BoardDto,
  BoardProjectionCardDto,
  BoardProjectionDto,
  CardDto,
  CardJourneyDto,
} from "@/infrastructure/generated/bindings";
import { mapNextCardActivity } from "@/infrastructure/transport/mappers/mapNextCardActivity";

const EMPTY_PROJECTION_FIELDS = {
  boardColumn: null,
  needsYouReason: null,
  journeySteps: [],
  labels: [],
  pendingApprovalCount: 0,
  agentProfileSlug: null,
} satisfies Pick<
  BoardCard,
  | "boardColumn"
  | "needsYouReason"
  | "journeySteps"
  | "labels"
  | "pendingApprovalCount"
  | "agentProfileSlug"
>;

export function mapBoardCard(dto: CardDto): BoardCard {
  const status = parseCardStatus(dto.status);
  if (!status) {
    throw new Error(`Unknown card status: ${dto.status}`);
  }
  const cardType = parseCardType(dto.card_type);
  const cardSize = parseCardSize(dto.card_size);
  const phase = parseCardPhase(dto.phase);
  if (!cardType || !cardSize || !phase) {
    throw new Error("Invalid card orchestration fields on wire DTO");
  }
  const activePhases = dto.active_phases
    .map((token) => parseCardPhase(token))
    .filter((value): value is NonNullable<typeof value> => value !== null);
  return {
    id: dto.id,
    title: dto.title,
    description: dto.description ?? "",
    status,
    cardType,
    cardSize,
    phase,
    activePhases,
    sprintId: dto.sprint_id ?? null,
    specDir: dto.spec_dir,
    approvedGates: dto.approved_gates ?? [],
    estimatedCostUsd: 0,
    ownerHandle: dto.owner_handle ?? null,
    labelIds: dto.label_ids ?? [],
    ...EMPTY_PROJECTION_FIELDS,
  };
}

function mapBoardProjectionCard(dto: BoardProjectionCardDto): BoardCard {
  const base = mapBoardCard(dto);
  const boardColumn = parseBoardColumn(dto.board_column);
  if (!boardColumn) {
    throw new Error(`Unknown board column: ${dto.board_column}`);
  }
  const needsYouReason = dto.needs_you_reason ? parseNeedsYouReason(dto.needs_you_reason) : null;
  const journeySteps = dto.journey_steps
    .map((stepDto) => {
      const step = parseCardJourneyStep(stepDto.step);
      const status = parseCardJourneyStepStatus(stepDto.status);
      if (!step || !status) {
        return null;
      }
      return { step, status };
    })
    .filter((value): value is NonNullable<typeof value> => value !== null);
  return {
    ...base,
    boardColumn,
    needsYouReason,
    journeySteps,
    labels: dto.labels.map((label) => ({
      id: label.id,
      name: label.name,
      swatch: label.swatch,
    })),
    pendingApprovalCount: dto.pending_approval_count,
    agentProfileSlug: dto.agent_profile_slug ?? null,
  };
}

export function mapBoardProjection(dto: BoardProjectionDto): BoardProjection {
  return {
    projectId: dto.project_id,
    cards: dto.cards.map(mapBoardProjectionCard),
    agentWorkingCount: dto.agent_working_count,
    agentWorkingLimit: dto.agent_working_limit,
    needsYouCount: dto.needs_you_count,
    columnCounts: dto.column_counts
      .map((entry) => {
        const column = parseBoardColumn(entry.column);
        if (!column) {
          return null;
        }
        return { column, count: entry.count };
      })
      .filter((value): value is NonNullable<typeof value> => value !== null),
  };
}

export function mapCardJourney(dto: CardJourneyDto): CardJourney {
  const currentStep = parseCardJourneyStep(dto.current_step);
  if (!currentStep) {
    throw new Error(`Unknown journey step: ${dto.current_step}`);
  }
  const steps = dto.steps
    .map((stepDto) => {
      const step = parseCardJourneyStep(stepDto.step);
      const status = parseCardJourneyStepStatus(stepDto.status);
      if (!step || !status) {
        return null;
      }
      return { step, status };
    })
    .filter((value): value is NonNullable<typeof value> => value !== null);
  return {
    card: mapBoardCard(dto),
    currentStep,
    steps,
    pendingGate: dto.pending_gate ?? null,
    nextActivity: mapNextCardActivity(dto.next_activity),
  };
}

export function mapBoard(dto: BoardDto): Board {
  return {
    projectId: dto.project_id,
    cards: dto.cards.map(mapBoardCard),
  };
}
