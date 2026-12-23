export type AttentionItem = {
  id: string;
  projectId: string;
  cardId: string | null;
  kind: string;
  title: string;
  createdAtUnixMs: number;
  acknowledgedAtUnixMs: number | null;
};
