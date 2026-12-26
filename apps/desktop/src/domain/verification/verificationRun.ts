import type { CardWorkStage } from "@/domain/board/cardStage";
import type { GateOutcome } from "@/domain/verification/gateOutcome";

export type GateAttempt = {
  attemptNumber: number;
  exitCode: number;
  outputHash: string;
  summaryExcerpt: string;
  durationMs: number;
  passed: boolean;
  outcome: GateOutcome;
};

export type VerificationRun = {
  runId: string;
  cardId: string;
  gateId: string;
  stage: CardWorkStage;
  attempts: GateAttempt[];
  outcome: GateOutcome;
  startedAtUnixMs: number;
  finishedAtUnixMs: number;
};
