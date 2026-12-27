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
  /** A command that came with the repository waits for a person of this computer. */
  confirmed: boolean;
};

export type UpsertStageHookInput = Omit<StageHook, "confirmed">;
