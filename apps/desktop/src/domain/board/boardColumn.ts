import type { CardStatus } from "@/domain/board/cardStatus";

/** Five-column Kanban v2 projection column. */
export type BoardColumn = "agent" | "you" | "waiting" | "homolog" | "done";

export const BOARD_COLUMN_ORDER: readonly BoardColumn[] = [
  "agent",
  "you",
  "waiting",
  "homolog",
  "done",
] as const;

const COLUMN_TO_LEGACY_STATUS: Record<BoardColumn, CardStatus> = {
  agent: "with_agent",
  you: "with_you",
  waiting: "waiting",
  homolog: "staging",
  done: "done",
};

/** Maps a board column to legacy {@link CardStatus} tokens (e2e / status pill compat). */
export function boardColumnToCardStatus(column: BoardColumn): CardStatus {
  return COLUMN_TO_LEGACY_STATUS[column];
}

/** Parses API / legacy column tokens into {@link BoardColumn}. */
export function parseBoardColumn(raw: string): BoardColumn | null {
  switch (raw) {
    case "agent":
    case "with_agent":
      return "agent";
    case "you":
    case "with_you":
      return "you";
    case "waiting":
      return "waiting";
    case "homolog":
    case "staging":
      return "homolog";
    case "done":
      return "done";
    default:
      return null;
  }
}

/** `data-testid` suffix for the modern column token. */
export function boardColumnTestId(column: BoardColumn): string {
  return `board-column-${column}`;
}

/** Legacy `data-testid` kept for existing e2e (`board-column-with_agent`, …). */
export function boardColumnLegacyTestId(column: BoardColumn): string {
  return `board-column-${boardColumnToCardStatus(column)}`;
}
