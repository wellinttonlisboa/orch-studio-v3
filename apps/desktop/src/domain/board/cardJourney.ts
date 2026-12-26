import type { BoardCard } from "@/domain/board/card";
import type { NextCardActivity } from "@/domain/board/cardReconcile";

export type CardJourney = {
  card: BoardCard;
  pendingGate: string | null;
  nextActivity: NextCardActivity;
};
