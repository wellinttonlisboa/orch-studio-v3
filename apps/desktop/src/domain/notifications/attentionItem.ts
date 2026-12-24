export type AttentionItem = {
  id: string;
  projectId: string;
  cardId: string | null;
  kind: string;
  severity: string;
  targetRoute: string;
  targetTab: string | null;
  title: string;
  createdAtUnixMs: number;
  acknowledgedAtUnixMs: number | null;
};
