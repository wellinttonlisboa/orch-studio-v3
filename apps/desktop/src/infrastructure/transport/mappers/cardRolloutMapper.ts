import type { BoardCard } from "@/domain/board/card";
import type {
  CardRollout,
  RolloutDeployment,
  RolloutValidationItem,
} from "@/domain/board/cardRollout";
import type {
  CardDto,
  CardRolloutDto,
  CardRolloutRecordDto,
  CompleteCardReleaseDto_Serialize,
  PromoteCardToProductionDto_Serialize,
  RolloutDeploymentDto,
  RolloutValidationItemDto,
} from "@/infrastructure/generated/bindings";
import { mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";

function mapDeployment(dto: RolloutDeploymentDto): RolloutDeployment {
  return {
    environment: dto.environment as RolloutDeployment["environment"],
    version: dto.version,
    featureFlag: dto.feature_flag,
    rolloutPercentage: dto.rollout_percentage,
    pipelineUrl: dto.pipeline_url ?? null,
    status: dto.status as RolloutDeployment["status"],
    deployedAt: dto.deployed_at ?? null,
    notes: dto.notes,
  };
}

function mapValidation(dto: RolloutValidationItemDto): RolloutValidationItem {
  return {
    id: dto.id,
    kind: dto.kind as RolloutValidationItem["kind"],
    code: dto.code,
    label: dto.label,
    status: dto.status as RolloutValidationItem["status"],
    evidenceNote: dto.evidence_note,
  };
}

export function mapCardRollout(dto: CardRolloutDto): CardRollout {
  return {
    cardId: dto.card_id,
    homolog: dto.homolog ? mapDeployment(dto.homolog) : null,
    production: dto.production ? mapDeployment(dto.production) : null,
    validations: dto.validations.map(mapValidation),
    releaseNotesGenerated: dto.release_notes_generated,
    postmortemGenerated: dto.postmortem_generated,
    hasReleaseMarkdown: dto.has_release_markdown,
    hasPostmortemMarkdown: dto.has_postmortem_markdown,
    requiresPostmortem: dto.requires_postmortem,
  };
}

export function mapCardRolloutRecord(dto: CardRolloutRecordDto): CardRollout {
  return mapCardRollout(dto.record);
}

export function mapPromoteRollout(dto: PromoteCardToProductionDto_Serialize): {
  card: BoardCard;
  rollout: CardRollout;
} {
  return {
    card: mapBoardCard(dto.card as CardDto),
    rollout: mapCardRolloutRecord(dto.rollout),
  };
}

export function mapCompleteRelease(dto: CompleteCardReleaseDto_Serialize): {
  card: BoardCard;
  rollout: CardRollout;
} {
  return {
    card: mapBoardCard(dto.card as CardDto),
    rollout: mapCardRolloutRecord(dto.rollout),
  };
}
