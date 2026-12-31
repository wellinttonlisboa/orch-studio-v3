import type { BoardCard } from "@/domain/board/card";
import type { CompozyBoardColumn as BoardColumn } from "@/domain/board/compozyBoardColumn";

export type IdeBoardAction = "answer" | "commitPr" | "openTab" | "start" | "merge" | "checks";

/** Right-hand action of a Compozy card, from its column and pull request. */
export function ideBoardCardAction(card: BoardCard, hasPullRequest: boolean): IdeBoardAction {
  const column: BoardColumn = card.boardColumn ?? "waiting";
  if (column === "needs_you") {
    return "answer";
  }
  if (column === "working") {
    return "commitPr";
  }
  if (column === "in_review") {
    return hasPullRequest ? "merge" : "checks";
  }
  if (column === "done") {
    return "openTab";
  }
  if (card.stage === "specify" || card.stage === "tasks") {
    return card.stage === "tasks" ? "start" : "openTab";
  }
  return hasPullRequest ? "checks" : "openTab";
}
