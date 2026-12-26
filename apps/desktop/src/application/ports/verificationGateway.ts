import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type {
  UpsertVerificationGateInput,
  VerificationGate,
} from "@/domain/verification/verificationGate";
import type { VerificationRun } from "@/domain/verification/verificationRun";

export type VerificationGateway = {
  readonly kind: TransportKind;
  listVerificationGates(projectId: string, stage?: CardJourneyStep): Promise<VerificationGate[]>;
  upsertVerificationGate(input: UpsertVerificationGateInput): Promise<VerificationGate>;
  deleteVerificationGate(projectId: string, gateId: string): Promise<void>;
  runVerificationGate(projectId: string, cardId: string, gateId: string): Promise<VerificationRun>;
  listCardVerificationRuns(
    projectId: string,
    cardId: string,
    stage?: CardJourneyStep,
  ): Promise<VerificationRun[]>;
};
