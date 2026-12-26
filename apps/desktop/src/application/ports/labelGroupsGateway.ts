import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardLabelChip } from "@/domain/board/cardLabel";
import type { LabelGroup } from "@/domain/board/labelGroup";

export type UpsertLabelGroupInput = {
  id: string;
  name: string;
  projectId: string | null;
  ordinal: number;
  labels: CardLabelChip[];
};

/** Port for delivery label groups (global + per-project). */
export interface LabelGroupsGateway {
  readonly kind: TransportKind;
  listLabelGroups(projectId?: string | null): Promise<LabelGroup[]>;
  upsertLabelGroup(input: UpsertLabelGroupInput): Promise<LabelGroup>;
  deleteLabelGroup(id: string, projectId?: string | null): Promise<void>;
}
