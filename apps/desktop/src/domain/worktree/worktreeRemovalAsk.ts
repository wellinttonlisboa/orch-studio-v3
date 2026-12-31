/** One pending Keep or Remove ask. */
export type WorktreeRemovalAsk = {
  projectId: string;
  cardId: string;
  humanId: string;
  branch: string;
  path: string;
  dirty: boolean;
  reason: "merged" | "done";
};

/** Answer of a person to a removal ask. */
export type WorktreeRemovalChoice = "keep" | "remove";
