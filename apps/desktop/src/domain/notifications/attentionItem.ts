export type AttentionItem = {
  id: string;
  projectId: string;
  cardId: string | null;
  /** Id of the question, approval, gate, or run that waits, when it is one of these. */
  subjectId: string | null;
  kind: string;
  severity: string;
  targetRoute: string;
  targetTab: string | null;
  title: string;
  createdAtUnixMs: number;
  acknowledgedAtUnixMs: number | null;
};
