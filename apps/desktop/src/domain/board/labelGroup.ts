import type { CardLabelChip } from "@/domain/board/cardLabel";

export type LabelGroup = {
  id: string;
  name: string;
  projectId: string | null;
  ordinal: number;
  labels: CardLabelChip[];
};
