import type { Sprint } from "@/domain/sprints/sprint";

/** The sprint a card is in, if any. */
export function sprintOfCard(sprints: Sprint[], projectId: string, cardId: string): Sprint | null {
  const link = `${projectId}:${cardId}`;
  return sprints.find((sprint) => sprint.linkedCardLinks.includes(link)) ?? null;
}
