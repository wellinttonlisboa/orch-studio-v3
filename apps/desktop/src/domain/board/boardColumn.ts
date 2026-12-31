/** Where a card shows on the board, computed by the backend. */
export const BOARD_COLUMN_ORDER = ["needs_you", "working", "waiting", "in_review", "done"] as const;

export type BoardColumn = (typeof BOARD_COLUMN_ORDER)[number];

export function parseBoardColumn(raw: string): BoardColumn | null {
  return BOARD_COLUMN_ORDER.find((column) => column === raw) ?? null;
}

/** `data-testid` of a column. */
export function boardColumnTestId(column: BoardColumn): string {
  return `board-column-${column}`;
}
