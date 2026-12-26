import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type { HookTiming } from "@/domain/stageHook/hookTiming";

export type StageHookExecution = {
  hookId: string;
  cardId: string;
  stage: CardJourneyStep;
  timing: HookTiming;
  exitCode: number;
  stdoutExcerpt: string;
  stderrExcerpt: string;
  durationMs: number;
  succeeded: boolean;
  executedAtUnixMs: number;
};
