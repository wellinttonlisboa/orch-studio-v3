import type { AutomationActionKind } from "@/domain/automations/automationActionKind";
import type { AutomationRunStatus } from "@/domain/automations/automationRunStatus";
import type { AutomationSourceKind } from "@/domain/automations/automationSourceKind";

export type AutomationRun = {
  id: string;
  sourceKind: AutomationSourceKind;
  sourceId: string;
  sourceName: string;
  projectId: string | null;
  actionKind: AutomationActionKind;
  status: AutomationRunStatus;
  summary: string;
  durationMs: number;
  startedAtUnixMs: number;
  finishedAtUnixMs: number;
};
