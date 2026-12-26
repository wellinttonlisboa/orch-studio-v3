import type { AutomationActionKind } from "@/domain/automations/automationActionKind";
import type { AutomationEventKind } from "@/domain/automations/automationEventKind";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";

export type EventTrigger = {
  id: string;
  projectId: string | null;
  name: string;
  eventKind: AutomationEventKind;
  stageFilter: CardJourneyStep | null;
  actionKind: AutomationActionKind;
  actionPayload: string | null;
  enabled: boolean;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
};

export type UpsertEventTriggerInput = {
  id: string;
  projectId: string | null;
  name: string;
  eventKind: AutomationEventKind;
  stageFilter: CardJourneyStep | null;
  actionKind: AutomationActionKind;
  actionPayload: string | null;
  enabled: boolean;
};
