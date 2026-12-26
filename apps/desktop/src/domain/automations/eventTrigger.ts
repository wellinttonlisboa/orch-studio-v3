import type { AutomationActionKind } from "@/domain/automations/automationActionKind";
import type { AutomationEventKind } from "@/domain/automations/automationEventKind";
import type { CardWorkStage } from "@/domain/board/cardStage";

export type EventTrigger = {
  id: string;
  projectId: string | null;
  name: string;
  eventKind: AutomationEventKind;
  stageFilter: CardWorkStage | null;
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
  stageFilter: CardWorkStage | null;
  actionKind: AutomationActionKind;
  actionPayload: string | null;
  enabled: boolean;
};
