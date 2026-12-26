import type {
  AgentQuestion,
  Approval,
  CardWorktree,
  GateEvaluation,
} from "@/domain/flow/flowTypes";

type GuardrailCheckDto = {
  id: string;
  verdict: string;
  message_code: string;
  detail: string | null;
};

type GateEvaluationDto = {
  gate: string;
  card_id: string;
  checks: GuardrailCheckDto[];
  allowed: boolean;
  overall_verdict: string;
};

type ApprovalDto = {
  id: string;
  card_id: string;
  scope_token: string;
  scope_label: string;
  status: string;
  required: boolean;
  requested_by: string;
  decided_by: string | null;
  rationale: string | null;
};

type AgentQuestionDto = {
  id: string;
  card_id: string;
  prompt: string;
  choices: { id: string; label: string }[];
  blocking: boolean;
  status: string;
  answer: string | null;
};

type CardWorktreeDto = {
  card_id: string;
  branch: string;
  path: string;
  head_commit: string;
  dirty: boolean;
};

export function mapGateEvaluation(dto: GateEvaluationDto): GateEvaluation {
  return {
    gate: dto.gate,
    cardId: dto.card_id,
    allowed: dto.allowed,
    overallVerdict: dto.overall_verdict,
    checks: dto.checks.map((check) => ({
      id: check.id,
      verdict: check.verdict as GateEvaluation["checks"][number]["verdict"],
      messageCode: check.message_code,
      detail: check.detail,
    })),
  };
}

export function mapApproval(dto: ApprovalDto): Approval {
  return {
    id: dto.id,
    cardId: dto.card_id,
    scopeToken: dto.scope_token,
    scopeLabel: dto.scope_label,
    status: dto.status,
    required: dto.required,
    requestedBy: dto.requested_by,
    decidedBy: dto.decided_by,
    rationale: dto.rationale,
  };
}

export function mapQuestion(dto: AgentQuestionDto): AgentQuestion {
  return {
    id: dto.id,
    cardId: dto.card_id,
    prompt: dto.prompt,
    choices: dto.choices.map((choice) => ({ id: choice.id, label: choice.label })),
    blocking: dto.blocking,
    status: dto.status,
    answer: dto.answer,
  };
}

export function mapWorktree(dto: CardWorktreeDto): CardWorktree {
  return {
    cardId: dto.card_id,
    branch: dto.branch,
    path: dto.path,
    headCommit: dto.head_commit,
    dirty: dto.dirty,
  };
}

export type { AgentQuestionDto, ApprovalDto, CardWorktreeDto, GateEvaluationDto };
