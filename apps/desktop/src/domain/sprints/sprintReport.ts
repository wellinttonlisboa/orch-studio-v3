/** Board-linked sprint completion metrics. */
export interface SprintReport {
  sprintId: string;
  totalLinkedCards: number;
  cardsByStage: Record<string, number>;
  doneCount: number;
  completionRatio: number;
}
