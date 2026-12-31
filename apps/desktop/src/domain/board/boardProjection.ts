import type { BoardCard } from "@/domain/board/card";
import type { CompozyBoardColumn } from "@/domain/board/compozyBoardColumn";

export type BoardColumnCount = {
  column: CompozyBoardColumn;
  count: number;
};

/** Projected Kanban payload (GET …/board/projection). */
export type BoardProjection = {
  projectId: string;
  cards: BoardCard[];
  agentWorkingCount: number;
  agentWorkingLimit: number;
  needsYouCount: number;
  columnCounts: BoardColumnCount[];
};
