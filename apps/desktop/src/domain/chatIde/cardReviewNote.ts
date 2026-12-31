/** An inline review note anchored to a line of a card worktree. */
export type CardReviewNote = {
  id: string;
  path: string;
  line: number;
  content: string;
  resolved: boolean;
};

/** What a person writes on a worktree line. */
export type AddCardReviewNoteInput = {
  path: string;
  line: number;
  content: string;
  providerSlug: string;
  modelId: string | null;
  reasoningEffort: string | null;
};
