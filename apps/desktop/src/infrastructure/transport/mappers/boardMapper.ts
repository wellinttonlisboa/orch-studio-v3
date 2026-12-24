import type { Board } from "@/domain/board/board";
import type { BoardCard } from "@/domain/board/card";
import { parseCardPhase } from "@/domain/board/cardPhase";
import { parseCardSize } from "@/domain/board/cardSize";
import { parseCardStatus } from "@/domain/board/cardStatus";
import { parseCardType } from "@/domain/board/cardType";
import type { BoardDto, CardDto } from "@/infrastructure/generated/bindings";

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
  };
}

export function mapBoard(dto: BoardDto): Board {
  return {
    projectId: dto.project_id,
    cards: dto.cards.map(mapBoardCard),
  };
}
