import type { TransportKind } from "@/application/ports/systemGateway";
import type { AutomationEventKind } from "@/domain/automations/automationEventKind";
import type { AutomationRun } from "@/domain/automations/automationRun";
import type { AutomationSourceKind } from "@/domain/automations/automationSourceKind";
import type { EventTrigger, UpsertEventTriggerInput } from "@/domain/automations/eventTrigger";
import type {
  ScheduledRoutine,
  UpsertScheduledRoutineInput,
} from "@/domain/automations/scheduledRoutine";

export type ListEventTriggersParams = {
  projectId?: string | null;
  eventKind?: AutomationEventKind;
};

export type ListAutomationRunsParams = {
  projectId?: string | null;
  sourceKind?: AutomationSourceKind;
  limit?: number;
};

export type AutomationsGateway = {
  readonly kind: TransportKind;
  listEventTriggers(params: ListEventTriggersParams): Promise<EventTrigger[]>;
  upsertEventTrigger(input: UpsertEventTriggerInput): Promise<EventTrigger>;
  deleteEventTrigger(triggerId: string): Promise<void>;
  listScheduledRoutines(projectId?: string | null): Promise<ScheduledRoutine[]>;
  upsertScheduledRoutine(input: UpsertScheduledRoutineInput): Promise<ScheduledRoutine>;
  /** Its next times. Refused when the schedule is not valid. */
  previewSchedule(schedule: string): Promise<number[]>;
  deleteScheduledRoutine(routineId: string): Promise<void>;
  runScheduledRoutine(routineId: string): Promise<AutomationRun>;
  listAutomationRuns(params: ListAutomationRunsParams): Promise<AutomationRun[]>;
};
