import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AgentQuestion,
  Approval,
  CardWorktree,
  GateEvaluation,
} from "@/domain/flow/flowTypes";

export interface FlowGateway {
  readonly kind: TransportKind;
  evaluateGates(projectId: string, cardId: string): Promise<GateEvaluation>;
  listApprovals(projectId: string, cardId?: string): Promise<Approval[]>;
  listQuestions(projectId: string, cardId?: string): Promise<AgentQuestion[]>;
  listWorktrees(projectId: string): Promise<CardWorktree[]>;
  createWorktree(projectId: string, cardId: string): Promise<CardWorktree>;
  removeWorktree(projectId: string, cardId: string, force: boolean): Promise<void>;
}
