/** Board-linked sprint completion metrics. */
export interface SprintReport {
  sprintId: string;
  totalLinkedCards: number;
  cardsByStatus: Record<string, number>;
  doneCount: number;
  completionRatio: number;
}
