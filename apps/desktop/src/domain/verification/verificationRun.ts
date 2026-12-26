import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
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
  stage: CardJourneyStep;
  attempts: GateAttempt[];
  outcome: GateOutcome;
  startedAtUnixMs: number;
  finishedAtUnixMs: number;
};
