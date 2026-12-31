/** Progress of one child card. */
export type ChildCardStatus = "waiting" | "implementing" | "testing" | "done" | "stopped";

/** A real card on a member project's board. */
export interface ChildCard {
  projectId: string;
  cardId: string | null;
  title: string;
  wave: number;
  producer: boolean;
  dependsOn: string[];
  status: ChildCardStatus;
  worktreePath: string | null;
  branch: string | null;
  runId: string | null;
}
