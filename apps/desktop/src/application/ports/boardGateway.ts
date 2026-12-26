import type { TransportKind } from "@/application/ports/systemGateway";
import type { Board } from "@/domain/board/board";
import type { BoardProjection } from "@/domain/board/boardProjection";
import type { BoardCard } from "@/domain/board/card";
import type { CardJourney } from "@/domain/board/cardJourney";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type { CardSize } from "@/domain/board/cardSize";
import type { CardStatus } from "@/domain/board/cardStatus";
import type { CardType } from "@/domain/board/cardType";

export type BoardProjectionFilters = {
  groupBy?: "status" | "type";
  ownership?: "mine" | "all";
  search?: string;
  labelId?: string | null;
  viewerHandle?: string | null;
};

export type TransitionCardJourneyStepInput = {
  step: CardJourneyStep;
  reopen?: boolean;
};

export type CreateBoardCardInput = {
  title: string;
  cardType?: CardType;
  cardSize?: CardSize;
  sprintId?: string | null;
  baseBranchOverride?: string | null;
};

/** Port for project Kanban boards. */
export interface BoardGateway {
  readonly kind: TransportKind;
  getBoard(projectId: string): Promise<Board>;
  createCard(projectId: string, input: CreateBoardCardInput): Promise<BoardCard>;
  updateCard(projectId: string, cardId: string, title: string, description?: string): Promise<void>;
  moveCard(projectId: string, cardId: string, status: CardStatus): Promise<void>;
  deleteCard(projectId: string, cardId: string): Promise<void>;
  getBoardProjection(projectId: string, filters: BoardProjectionFilters): Promise<BoardProjection>;
  getCardJourney(projectId: string, cardId: string): Promise<CardJourney>;
  transitionJourneyStep(
    projectId: string,
    cardId: string,
    input: TransitionCardJourneyStepInput,
  ): Promise<BoardCard>;
}
