import type { TransportKind } from "@/application/ports/systemGateway";
import type { Board } from "@/domain/board/board";
import type { BoardProjection } from "@/domain/board/boardProjection";
import type { BoardCard } from "@/domain/board/card";
import type { CardJourney } from "@/domain/board/cardJourney";
import type { CardPipeline } from "@/domain/board/cardPipeline";
import type { CardSize } from "@/domain/board/cardSize";
import type { CardWorkStage } from "@/domain/board/cardStage";

export type BoardProjectionFilters = {
  ownership?: "mine" | "all";
  search?: string;
  labelId?: string | null;
  viewerHandle?: string | null;
};

export type CreateBoardCardInput = {
  title: string;
  cardSize?: CardSize;
  sprintId?: string | null;
  baseBranchOverride?: string | null;
};

export type UpdateBoardCardInput = {
  title: string;
  /** What is missing stays as it is. */
  description?: string;
  cardSize?: CardSize;
  labelIds?: string[];
};

/** Port for project Kanban boards. */
export interface BoardGateway {
  readonly kind: TransportKind;
  getBoard(projectId: string): Promise<Board>;
  createCard(projectId: string, input: CreateBoardCardInput): Promise<BoardCard>;
  updateCard(projectId: string, cardId: string, input: UpdateBoardCardInput): Promise<void>;
  deleteCard(projectId: string, cardId: string): Promise<void>;
  getBoardProjection(projectId: string, filters: BoardProjectionFilters): Promise<BoardProjection>;
  getCardJourney(projectId: string, cardId: string): Promise<CardJourney>;
  getCardPipeline(projectId: string, cardId: string): Promise<CardPipeline>;
  transitionStage(projectId: string, cardId: string, stage: CardWorkStage): Promise<BoardCard>;
}
