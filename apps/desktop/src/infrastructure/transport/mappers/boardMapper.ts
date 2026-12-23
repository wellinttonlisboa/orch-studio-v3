import type { Board } from "@/domain/board/board";
import type { BoardCard } from "@/domain/board/card";
import { parseCardStatus } from "@/domain/board/cardStatus";
import type { BoardDto, CardDto } from "@/infrastructure/generated/bindings";

export function mapBoardCard(dto: CardDto): BoardCard {
  const status = parseCardStatus(dto.status);
  if (!status) {
    throw new Error(`Unknown card status: ${dto.status}`);
  }
  return {
    id: dto.id,
    title: dto.title,
    description: dto.description ?? "",
    status,
  };
}

export function mapBoard(dto: BoardDto): Board {
  return {
    projectId: dto.project_id,
    cards: dto.cards.map(mapBoardCard),
  };
}
