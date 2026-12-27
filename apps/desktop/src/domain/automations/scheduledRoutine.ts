import type { AutomationActionKind } from "@/domain/automations/automationActionKind";

export type ScheduledRoutine = {
  id: string;
  projectId: string | null;
  name: string;
  cronExpression: string;
  actionKind: AutomationActionKind;
  actionPayload: string | null;
  enabled: boolean;
  /** Whether a person said that it may run by itself: routines of earlier versions wait for it. */
  confirmed: boolean;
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
