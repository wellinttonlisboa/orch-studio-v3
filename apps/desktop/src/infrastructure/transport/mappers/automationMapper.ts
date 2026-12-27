import { isAutomationActionKind } from "@/domain/automations/automationActionKind";
import { isAutomationEventKind } from "@/domain/automations/automationEventKind";
import type { AutomationRun } from "@/domain/automations/automationRun";
import { isAutomationRunStatus } from "@/domain/automations/automationRunStatus";
import { isAutomationSourceKind } from "@/domain/automations/automationSourceKind";
import type { EventTrigger, UpsertEventTriggerInput } from "@/domain/automations/eventTrigger";
import type {
  ScheduledRoutine,
  UpsertScheduledRoutineInput,
} from "@/domain/automations/scheduledRoutine";
import { parseCardWorkStage } from "@/domain/board/cardStage";
import type {
  AutomationRunDto,
  EventTriggerDto,
  ScheduledRoutineDto,
  UpsertEventTriggerBody,
  UpsertScheduledRoutineBody,
} from "@/infrastructure/generated/bindings";
import { mapActivityText } from "@/infrastructure/transport/mappers/activityTextMapper";

function requireEventKind(raw: string): EventTrigger["eventKind"] {
  if (!isAutomationEventKind(raw)) {
    throw new Error(`invalid automation event kind: ${raw}`);
  }
  return raw;
}

function requireActionKind(raw: string): EventTrigger["actionKind"] {
  if (!isAutomationActionKind(raw)) {
    throw new Error(`invalid automation action kind: ${raw}`);
  }
  return raw;
}

export function mapEventTrigger(dto: EventTriggerDto): EventTrigger {
  const stageFilter = dto.stage_filter ? parseCardWorkStage(dto.stage_filter) : null;
  return {
    id: dto.id,
    projectId: dto.project_id ?? null,
    name: dto.name,
    eventKind: requireEventKind(dto.event_kind),
    stageFilter: stageFilter ?? null,
    actionKind: requireActionKind(dto.action_kind),
    actionPayload: dto.action_payload ?? null,
    enabled: dto.enabled,
    createdAtUnixMs: dto.created_at_unix_ms ?? 0,
    updatedAtUnixMs: dto.updated_at_unix_ms ?? 0,
  };
}

export function mapScheduledRoutine(dto: ScheduledRoutineDto): ScheduledRoutine {
  return {
    id: dto.id,
    projectId: dto.project_id ?? null,
    name: dto.name,
    cronExpression: dto.cron_expression,
    actionKind: requireActionKind(dto.action_kind),
    actionPayload: dto.action_payload ?? null,
    enabled: dto.enabled,
    confirmed: dto.confirmed,
    lastRunAtUnixMs: dto.last_run_at_unix_ms ?? null,
    nextRunAtUnixMs: dto.next_run_at_unix_ms ?? null,
    createdAtUnixMs: dto.created_at_unix_ms ?? 0,
    updatedAtUnixMs: dto.updated_at_unix_ms ?? 0,
  };
}

export function mapAutomationRun(dto: AutomationRunDto): AutomationRun {
  if (!isAutomationSourceKind(dto.source_kind)) {
    throw new Error(`invalid automation source kind: ${dto.source_kind}`);
  }
  if (!isAutomationRunStatus(dto.status)) {
    throw new Error(`invalid automation run status: ${dto.status}`);
  }
  return {
    id: dto.id,
    sourceKind: dto.source_kind,
    sourceId: dto.source_id,
    sourceName: dto.source_name,
    projectId: dto.project_id ?? null,
    actionKind: requireActionKind(dto.action_kind),
    status: dto.status,
    summary: mapActivityText(dto.summary),
    durationMs: dto.duration_ms ?? 0,
    startedAtUnixMs: dto.started_at_unix_ms ?? 0,
    finishedAtUnixMs: dto.finished_at_unix_ms ?? 0,
  };
}

export function toUpsertEventTriggerBody(input: UpsertEventTriggerInput): UpsertEventTriggerBody {
  return {
    id: input.id,
    project_id: input.projectId,
    name: input.name,
    event_kind: input.eventKind,
    stage_filter: input.stageFilter,
    action_kind: input.actionKind,
    action_payload: input.actionPayload,
    enabled: input.enabled,
  };
}

export function toUpsertScheduledRoutineBody(
  input: UpsertScheduledRoutineInput,
): UpsertScheduledRoutineBody {
  return {
    id: input.id,
    project_id: input.projectId,
    name: input.name,
    cron_expression: input.cronExpression,
    action_kind: input.actionKind,
    action_payload: input.actionPayload,
    enabled: input.enabled,
  };
}
