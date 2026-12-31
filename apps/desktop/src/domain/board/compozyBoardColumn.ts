/** Compozy board columns, computed by the backend. */
export const COMPOZY_BOARD_COLUMN_ORDER = [
  "needs_you",
  "working",
  "waiting",
  "in_review",
  "done",
] as const;

export type CompozyBoardColumn = (typeof COMPOZY_BOARD_COLUMN_ORDER)[number];

export function parseCompozyBoardColumn(raw: string): CompozyBoardColumn | null {
  return COMPOZY_BOARD_COLUMN_ORDER.find((column) => column === raw) ?? null;
}

/** `data-testid` of a Compozy column. */
export function compozyBoardColumnTestId(column: CompozyBoardColumn): string {
  return `board-column-${column}`;
}
