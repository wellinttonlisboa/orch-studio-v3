/** Beside the documents of the card, since the checks look at them. */
export function cardChecksQueryKey(projectId: string, cardId: string) {
  return ["spec-kit", "checks", projectId, cardId] as const;
}
