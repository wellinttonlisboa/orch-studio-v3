import type { StageAgentRow, StageAgents } from "@/domain/agentProfile/stageAgents";
import { parseCardWorkStage } from "@/domain/board/cardStage";
import type {
  SaveStageAgentsBody,
  StageAgentRowDto,
  StageAgentsDto,
} from "@/infrastructure/generated/bindings";

export function mapStageAgents(dto: StageAgentsDto): StageAgents {
  return { defaultProvider: dto.default_provider ?? null, stages: dto.stages.flatMap(mapRow) };
}

function mapRow(dto: StageAgentRowDto): StageAgentRow[] {
  const stage = parseCardWorkStage(dto.stage);
  if (!stage) {
    return [];
  }
  const origin = dto.agent?.origin;
  return [
    {
      stage,
      profileSlug: dto.profile_slug ?? null,
      providerSlug: dto.provider_slug ?? null,
      missingProfile: dto.missing_profile ?? null,
      agent: dto.agent
        ? {
            profileSlug: dto.agent.profile_slug ?? null,
            profileName: dto.agent.profile_name ?? null,
            providerSlug: dto.agent.provider_slug,
            origin: origin === "project" || origin === "global" ? origin : "automatic",
          }
        : null,
    },
  ];
}

export function toStageAgentsBody(agents: StageAgents): SaveStageAgentsBody {
  return {
    default_provider: agents.defaultProvider,
    stages: agents.stages
      .filter((row) => row.profileSlug || row.providerSlug)
      .map((row) => ({
        stage: row.stage,
        profile_slug: row.profileSlug,
        provider_slug: row.providerSlug,
      })),
  };
}
