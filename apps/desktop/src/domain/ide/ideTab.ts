export type IdeTabKind = "agent" | "diff" | "terminal" | "board" | "screen";

export type IdeTab = {
  id: string;
  kind: IdeTabKind;
  titleKey: string;
  titleValues?: Record<string, string>;
  to: string;
  search?: Record<string, string | undefined>;
  closable: boolean;
};
