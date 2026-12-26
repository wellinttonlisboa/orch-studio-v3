import type { BoardColumn } from "@/domain/board/boardColumn";
import type { CardJourneyStepView } from "@/domain/board/cardJourneyStep";
import type { CardLabelChip } from "@/domain/board/cardLabel";
import type { CardPhase } from "@/domain/board/cardPhase";
import type { CardSize } from "@/domain/board/cardSize";
import type { CardStatus } from "@/domain/board/cardStatus";
import type { CardType } from "@/domain/board/cardType";
import type { NeedsYouReason } from "@/domain/board/needsYouReason";

/** Work item on a project board. */
export interface BoardCard {
  id: string;
  title: string;
  description: string;
  status: CardStatus;
  cardType: CardType;
  cardSize: CardSize;
  phase: CardPhase;
  activePhases: CardPhase[];
  sprintId: string | null;
  specDir: string;
  /** Human gate tokens already approved on this card. */
  approvedGates: string[];
  /** Accumulated agent run cost when known (USD). */
  estimatedCostUsd: number;
  ownerHandle: string | null;
  labelIds: string[];
  /** Filled on board projection responses. */
  boardColumn: BoardColumn | null;
  needsYouReason: NeedsYouReason | null;
  journeySteps: CardJourneyStepView[];
  labels: CardLabelChip[];
  pendingApprovalCount: number;
  agentProfileSlug: string | null;
}
