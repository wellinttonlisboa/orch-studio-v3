import type { UpdateSprintInput } from "@/application/ports/sprintGateway";
import type { Sprint } from "@/domain/sprints/sprint";
import type { SprintReport } from "@/domain/sprints/sprintReport";
import { parseSprintScope } from "@/domain/sprints/sprintScope";
import { parseSprintStatus } from "@/domain/sprints/sprintStatus";
import type {
  SprintDto,
  SprintReportDto,
  UpdateSprintInputDto,
} from "@/infrastructure/generated/bindings";

export function toUpdateSprintInput(input: UpdateSprintInput): UpdateSprintInputDto {
  return {
    name: input.name,
    goal: input.goal,
    start_date_unix_ms: input.startDateUnixMs,
    end_date_unix_ms: input.endDateUnixMs,
    status: input.status ?? null,
  };
}

function unixMs(value: number | null | undefined): number {
  return value ?? 0;
}

export function mapSprint(dto: SprintDto): Sprint {
  const scope = parseSprintScope(dto.scope_kind);
  const status = parseSprintStatus(dto.status);
  if (!scope || !status) {
    throw new Error(`Invalid sprint dto: scope=${dto.scope_kind} status=${dto.status}`);
  }
  return {
    id: dto.id,
    scope,
    projectId: dto.project_id ?? null,
    name: dto.name,
    goal: dto.goal,
    startDateUnixMs: unixMs(dto.start_date_unix_ms),
    endDateUnixMs: dto.end_date_unix_ms ?? null,
    status,
    linkedCardLinks: dto.linked_card_links,
    linkedProjectIds: dto.linked_project_ids,
    createdAtUnixMs: unixMs(dto.created_at_unix_ms),
    updatedAtUnixMs: unixMs(dto.updated_at_unix_ms),
  };
}

export function mapSprintReport(dto: SprintReportDto): SprintReport {
  return {
    sprintId: dto.sprint_id,
    totalLinkedCards: dto.total_linked_cards,
    cardsByStatus: dto.cards_by_status,
    doneCount: dto.done_count,
    completionRatio: dto.completion_ratio ?? 0,
  };
}
