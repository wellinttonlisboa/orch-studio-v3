/** Beside the documents of the card, since the prompts come from them. */
export function taskPromptsQueryKey(projectId: string, cardId: string) {
  return ["spec-kit", "tasks", projectId, cardId] as const;
}
