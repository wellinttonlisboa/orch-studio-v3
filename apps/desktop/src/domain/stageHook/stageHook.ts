import type { CardWorkStage } from "@/domain/board/cardStage";
import type { HookTiming } from "@/domain/stageHook/hookTiming";

export type StageHook = {
  id: string;
  projectId: string | null;
  stage: CardWorkStage;
  timing: HookTiming;
  name: string;
  command: string;
  timeoutSecs: number;
  failClosed: boolean;
  enabled: boolean;
};

export type UpsertStageHookInput = StageHook;
