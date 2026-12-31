/** A tab that can sit in an editor pane. */
export type EditorTabKind = "agent" | "diff" | "terminal" | "board" | "file";

export type EditorTab = {
  kind: EditorTabKind;
  cardId: string | null;
  path: string | null;
};

export type EditorSplitDirection = "right" | "down";

export type EditorSplitLayout = {
  direction: EditorSplitDirection;
  secondary: EditorTab;
};

/** Persistence key of a card, or of the board when no card is open. */
export function editorSplitKey(cardId: string | null): string {
  return cardId ?? "board";
}
