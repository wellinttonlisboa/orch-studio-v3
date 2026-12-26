import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";

export type VerificationGate = {
  id: string;
  projectId: string;
  stage: CardJourneyStep;
  name: string;
  command: string;
  maxAttempts: number;
  noProgressWindow: number;
  timeoutSecs: number;
  enabled: boolean;
  blocking: boolean;
  rubricCriteria: string[];
};

export type UpsertVerificationGateInput = Omit<VerificationGate, "projectId"> & {
  projectId: string;
};
