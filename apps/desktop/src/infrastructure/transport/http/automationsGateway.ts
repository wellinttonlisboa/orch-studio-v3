import type {
  AutomationsGateway,
  ListAutomationRunsParams,
  ListEventTriggersParams,
} from "@/application/ports/automationsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { UpsertEventTriggerInput } from "@/domain/automations/eventTrigger";
import type { UpsertScheduledRoutineInput } from "@/domain/automations/scheduledRoutine";
import type {
  AutomationRunDto,
  EventTriggerDto,
  ScheduledRoutineDto,
} from "@/infrastructure/generated/bindings";
import {
  mapAutomationRun,
  mapEventTrigger,
  mapScheduledRoutine,
  toUpsertEventTriggerBody,
  toUpsertScheduledRoutineBody,
} from "@/infrastructure/transport/mappers/automationMapper";
import { apiUrl, deleteJson, getJson, postJson, putJson, resolveApiBaseUrl } from "./client";

function eventTriggersUrl(baseUrl: string, params: ListEventTriggersParams): string {
  const search = new URLSearchParams();
  if (params.projectId) {
    search.set("project_id", params.projectId);
  }
  if (params.eventKind) {
    search.set("event_kind", params.eventKind);
  }
  const qs = search.toString();
  return apiUrl(`/api/v3/automations/event-triggers${qs ? `?${qs}` : ""}`, baseUrl);
}

function scheduledRoutinesUrl(baseUrl: string, projectId?: string | null): string {
  const search = new URLSearchParams();
  if (projectId) {
    search.set("project_id", projectId);
  }
  const qs = search.toString();
  return apiUrl(`/api/v3/automations/scheduled-routines${qs ? `?${qs}` : ""}`, baseUrl);
}

function automationRunsUrl(baseUrl: string, params: ListAutomationRunsParams): string {
  const search = new URLSearchParams();
  if (params.projectId) {
    search.set("project_id", params.projectId);
  }
  if (params.sourceKind) {
    search.set("source_kind", params.sourceKind);
  }
  if (params.limit !== undefined) {
    search.set("limit", String(params.limit));
  }
  const qs = search.toString();
  return apiUrl(`/api/v3/automations/runs${qs ? `?${qs}` : ""}`, baseUrl);
}

export function createHttpAutomationsGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): AutomationsGateway {
  return {
    kind,
    async listEventTriggers(params) {
      const list = await getJson<EventTriggerDto[]>(eventTriggersUrl(baseUrl, params));
      return list.map(mapEventTrigger);
    },
    async upsertEventTrigger(input: UpsertEventTriggerInput) {
      const dto = await putJson<EventTriggerDto>(
        apiUrl("/api/v3/automations/event-triggers", baseUrl),
        toUpsertEventTriggerBody(input),
      );
      return mapEventTrigger(dto);
    },
    async deleteEventTrigger(triggerId) {
      await deleteJson(
        apiUrl(`/api/v3/automations/event-triggers/${encodeURIComponent(triggerId)}`, baseUrl),
      );
    },
    async listScheduledRoutines(projectId) {
      const list = await getJson<ScheduledRoutineDto[]>(scheduledRoutinesUrl(baseUrl, projectId));
      return list.map(mapScheduledRoutine);
    },
    async upsertScheduledRoutine(input: UpsertScheduledRoutineInput) {
      const dto = await putJson<ScheduledRoutineDto>(
        apiUrl("/api/v3/automations/scheduled-routines", baseUrl),
        toUpsertScheduledRoutineBody(input),
      );
      return mapScheduledRoutine(dto);
    },
    async deleteScheduledRoutine(routineId) {
      await deleteJson(
        apiUrl(`/api/v3/automations/scheduled-routines/${encodeURIComponent(routineId)}`, baseUrl),
      );
    },
    async runScheduledRoutine(routineId) {
      const dto = await postJson<AutomationRunDto>(
        apiUrl(
          `/api/v3/automations/scheduled-routines/${encodeURIComponent(routineId)}/run`,
          baseUrl,
        ),
        {},
      );
      return mapAutomationRun(dto);
    },
    async listAutomationRuns(params) {
      const list = await getJson<AutomationRunDto[]>(automationRunsUrl(baseUrl, params));
      return list.map(mapAutomationRun);
    },
  };
}
