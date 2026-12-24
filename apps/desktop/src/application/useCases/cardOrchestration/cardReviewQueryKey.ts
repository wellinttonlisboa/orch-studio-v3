export function cardReviewQueryKey(projectId: string, cardId: string) {
  return ["cardReview", projectId, cardId] as const;
}
