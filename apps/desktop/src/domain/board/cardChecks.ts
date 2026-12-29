import type { CardWorkStage } from "@/domain/board/cardStage";

/** A look at the documents of a card, or at what the code does about them. */
export type SpecCheck = "checklist" | "analyze" | "converge";

/** A question about the text of the requirements. Only a person ticks it. */
export type ChecklistItem = {
  id: string;
  text: string;
  /** Requirement that it is about, or empty. */
  about: string;
  /** Whether the spec says nothing about it. */
  gap: boolean;
  checked: boolean;
};

export type SpecCheckLevel = "fine" | "gap" | "conflict";

export type SpecCheckItem = {
  level: SpecCheckLevel;
  title: string;
  text: string;
  /** Stage where it is solved. */
  solvedIn: CardWorkStage | null;
};

export type SpecCheckReport = {
  summary: string;
  items: SpecCheckItem[];
  /** Whether the work that it looked at was done again. */
  outdated: boolean;
};

export type CardChecks = {
  checklist: ChecklistItem[];
  analysis: SpecCheckReport | null;
  convergence: SpecCheckReport | null;
};

/** The questions that nobody answered yet. */
export function openQuestions(checklist: ChecklistItem[]): number {
  return checklist.filter((own) => !own.checked).length;
}
