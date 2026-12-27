import type { CardWorkStage } from "@/domain/board/cardStage";

export type VerificationGate = {
  id: string;
  projectId: string;
  stage: CardWorkStage;
  name: string;
  command: string;
  maxAttempts: number;
  noProgressWindow: number;
  timeoutSecs: number;
  enabled: boolean;
  blocking: boolean;
  rubricCriteria: string[];
  /** A command that came with the repository waits for a person of this computer. */
  confirmed: boolean;
};

export type UpsertVerificationGateInput = Omit<VerificationGate, "confirmed">;
