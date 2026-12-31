import type { BoardColumn } from "@/domain/board/boardColumn";
import type { CompozyBoardColumn } from "@/domain/board/compozyBoardColumn";

/** Maps a Compozy column onto the catalog StatusPill tokens. */
export function catalogBoardColumn(column: CompozyBoardColumn): BoardColumn {
  if (column === "needs_you") {
    return "you";
  }
  if (column === "working") {
    return "agent";
  }
  if (column === "in_review") {
    return "homolog";
  }
  return column;
}
