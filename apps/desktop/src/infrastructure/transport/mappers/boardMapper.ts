import type { Board } from "@/domain/board/board";
import { parseBoardColumn } from "@/domain/board/boardColumn";
import type { BoardProjection } from "@/domain/board/boardProjection";
import type { BoardCard } from "@/domain/board/card";
import type { CardJourney } from "@/domain/board/cardJourney";
import { parseCardSize } from "@/domain/board/cardSize";
import {
  type CardStageView,
  parseCardStage,
  parseCardStageProgress,
  parseCardWorkStage,
} from "@/domain/board/cardStage";
import { parseCardType } from "@/domain/board/cardType";
import { parseNeedsYouReason } from "@/domain/board/needsYouReason";
import type {
  BoardDto,
  BoardProjectionCardDto,
  BoardProjectionDto,
  CardDto,
  CardJourneyDto,
  CardStageDto,
} from "@/infrastructure/generated/bindings";
import { mapNextCardActivity } from "@/infrastructure/transport/mappers/mapNextCardActivity";

const EMPTY_PROJECTION_FIELDS = {
  boardColumn: null,
  needsYouReason: null,
  stages: [],
  labels: [],
  pendingApprovalCount: 0,
  agentProfileSlug: null,
} satisfies Pick<
  BoardCard,
  | "boardColumn"
  | "needsYouReason"
  | "stages"
  | "labels"
  | "pendingApprovalCount"
  | "agentProfileSlug"
>;

export function mapBoardCard(dto: CardDto): BoardCard {
  const cardType = parseCardType(dto.card_type);
  const cardSize = parseCardSize(dto.card_size);
  const stage = parseCardStage(dto.stage);
  if (!cardType || !cardSize || !stage) {
    throw new Error("Invalid card orchestration fields on wire DTO");
  }
  const activeStages = dto.active_stages.map(parseCardStage).filter((value) => value !== null);
  return {
    id: dto.id,
    title: dto.title,
    description: dto.description ?? "",
    cardType,
    cardSize,
    stage,
    activeStages,
    sprintId: dto.sprint_id ?? null,
    specDir: dto.spec_dir,
    approvedGates: dto.approved_gates ?? [],
    estimatedCostUsd: 0,
    ownerHandle: dto.owner_handle ?? null,
    labelIds: dto.label_ids ?? [],
    ...EMPTY_PROJECTION_FIELDS,
  };
}

/** Fields computed by the backend, the same on every screen. */
function mapSituation(dto: {
  board_column: string;
  needs_you_reason?: string | null;
  stages: CardStageDto[];
}): Pick<BoardCard, "boardColumn" | "needsYouReason" | "stages"> {
  const boardColumn = parseBoardColumn(dto.board_column);
  if (!boardColumn) {
    throw new Error(`Unknown board column: ${dto.board_column}`);
  }
  return {
    boardColumn,
    needsYouReason: dto.needs_you_reason ? parseNeedsYouReason(dto.needs_you_reason) : null,
    stages: dto.stages.flatMap(mapStageView),
  };
}

function mapStageView(dto: CardStageDto): CardStageView[] {
  const stage = parseCardWorkStage(dto.stage);
  const progress = parseCardStageProgress(dto.progress);
  return stage && progress ? [{ stage, progress }] : [];
}

function mapBoardProjectionCard(dto: BoardProjectionCardDto): BoardCard {
  return {
    ...mapBoardCard(dto),
    ...mapSituation(dto),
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
  return {
    card: { ...mapBoardCard(dto), ...mapSituation(dto) },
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
