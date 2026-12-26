import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type { HookTiming } from "@/domain/stageHook/hookTiming";

export type StageHook = {
  id: string;
  projectId: string | null;
  stage: CardJourneyStep;
  timing: HookTiming;
  name: string;
  command: string;
  timeoutSecs: number;
  failClosed: boolean;
  enabled: boolean;
};

export type UpsertStageHookInput = StageHook;
