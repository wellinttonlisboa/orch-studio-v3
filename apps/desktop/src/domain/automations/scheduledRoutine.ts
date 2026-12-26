import type { AutomationActionKind } from "@/domain/automations/automationActionKind";

export type ScheduledRoutine = {
  id: string;
  projectId: string | null;
  name: string;
  cronExpression: string;
  actionKind: AutomationActionKind;
  actionPayload: string | null;
  enabled: boolean;
  lastRunAtUnixMs: number | null;
  nextRunAtUnixMs: number | null;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
};

export type UpsertScheduledRoutineInput = {
  id: string;
  projectId: string | null;
  name: string;
  cronExpression: string;
  actionKind: AutomationActionKind;
  actionPayload: string | null;
  enabled: boolean;
};
