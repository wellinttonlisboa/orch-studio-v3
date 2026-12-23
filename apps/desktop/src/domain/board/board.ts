import type { BoardCard } from "@/domain/board/card";

/** Kanban board for one project. */
export interface Board {
  projectId: string;
  cards: BoardCard[];
}
