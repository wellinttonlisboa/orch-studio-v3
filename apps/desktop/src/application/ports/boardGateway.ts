import type { TransportKind } from "@/application/ports/systemGateway";
import type { Board } from "@/domain/board/board";
import type { BoardCard } from "@/domain/board/card";
import type { CardStatus } from "@/domain/board/cardStatus";

/** Port for project Kanban boards. */
export interface BoardGateway {
  readonly kind: TransportKind;
  getBoard(projectId: string): Promise<Board>;
  createCard(projectId: string, title: string): Promise<BoardCard>;
  updateCard(projectId: string, cardId: string, title: string, description?: string): Promise<void>;
  moveCard(projectId: string, cardId: string, status: CardStatus): Promise<void>;
  deleteCard(projectId: string, cardId: string): Promise<void>;
}
