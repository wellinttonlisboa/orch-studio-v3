import type { CardLabelChip } from "@/domain/board/cardLabel";
import type { LabelGroup } from "@/domain/board/labelGroup";
import type { CardLabelDto, LabelGroupDto } from "@/infrastructure/generated/bindings";

function mapCardLabel(dto: CardLabelDto): CardLabelChip {
  return { id: dto.id, name: dto.name, swatch: dto.swatch };
}

export function mapLabelGroup(dto: LabelGroupDto): LabelGroup {
  return {
    id: dto.id,
    name: dto.name,
    projectId: dto.project_id ?? null,
    ordinal: dto.ordinal,
    labels: dto.labels.map(mapCardLabel),
  };
}
