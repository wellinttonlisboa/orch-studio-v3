import type { CardWorkStage } from "@/domain/board/cardStage";
import type { HookTiming } from "@/domain/stageHook/hookTiming";

export type StageHookExecution = {
  hookId: string;
  cardId: string;
  stage: CardWorkStage;
  timing: HookTiming;
  exitCode: number;
  stdoutExcerpt: string;
  stderrExcerpt: string;
  durationMs: number;
  succeeded: boolean;
  executedAtUnixMs: number;
};
