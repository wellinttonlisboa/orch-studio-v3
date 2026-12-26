import type { BoardColumn } from "@/domain/board/boardColumn";
import type { BoardCard } from "@/domain/board/card";

export type BoardColumnCount = {
  column: BoardColumn;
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
