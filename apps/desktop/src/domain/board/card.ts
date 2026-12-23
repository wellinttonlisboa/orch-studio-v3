import type { CardStatus } from "@/domain/board/cardStatus";

/** Work item on a project board. */
export interface BoardCard {
  id: string;
  title: string;
  status: CardStatus;
}
