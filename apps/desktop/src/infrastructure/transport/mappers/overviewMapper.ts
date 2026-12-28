import type { EndedToday, WorkOverview } from "@/domain/overview/workOverview";
import type { EndedTodayDto, WorkOverviewDto } from "@/infrastructure/generated/bindings";
import { mapAgentRunSummary } from "@/infrastructure/transport/mappers/agentRunMapper";

export function mapWorkOverview(dto: WorkOverviewDto): WorkOverview {
  return {
    personName: dto.person_name ?? null,
    completedToday: dto.completed_today,
    failedToday: dto.failed_today,
    deliveredAtUnixMs: dto.delivered_at.map(Date.parse).filter(Number.isFinite),
    proposals: dto.proposals.map((own) => ({ projectId: own.project_id, count: own.count })),
  };
}

export function mapEndedToday(dto: EndedTodayDto): EndedToday {
  return {
    total: dto.total,
    runs: dto.runs.map((own) => ({
      ...mapAgentRunSummary(own.run),
      projectId: own.project_id,
      conversationId: own.run.run.conversation_id ?? null,
      title: own.title,
    })),
  };
}
