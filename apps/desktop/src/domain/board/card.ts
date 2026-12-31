import type { CardLabelChip } from "@/domain/board/cardLabel";
import type { CardSize } from "@/domain/board/cardSize";
import type { CardStage, CardStageView } from "@/domain/board/cardStage";
import type { CompozyBoardColumn } from "@/domain/board/compozyBoardColumn";
import type { NeedsYouReason } from "@/domain/board/needsYouReason";

/** Work item on a project board. */
export interface BoardCard {
  id: string;
  /** Short display id such as `SP-131`. */
  humanId: string | null;
  title: string;
  description: string;
  cardSize: CardSize;
  stage: CardStage;
  sprintId: string | null;
  specDir: string;
  /** Human gate tokens already approved on this card. */
  approvedGates: string[];
  /** Accumulated agent run cost when known (USD). */
  estimatedCostUsd: number;
  ownerHandle: string | null;
  labelIds: string[];
  /** Filled on board projection responses. */
  boardColumn: CompozyBoardColumn | null;
  needsYouReason: NeedsYouReason | null;
  stages: CardStageView[];
  labels: CardLabelChip[];
  pendingApprovalCount: number;
  agentProfileSlug: string | null;
}
