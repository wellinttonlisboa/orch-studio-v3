export type GuardrailCheck = {
  id: string;
  verdict: "pass" | "warn" | "block";
  messageCode: string;
  detail: string | null;
};

export type GateEvaluation = {
  gate: string;
  cardId: string;
  checks: GuardrailCheck[];
  allowed: boolean;
  overallVerdict: string;
};

export type Approval = {
  id: string;
  cardId: string;
  scopeToken: string;
  scopeLabel: string;
  status: string;
  required: boolean;
  requestedBy: string;
  decidedBy: string | null;
  rationale: string | null;
};

export type AgentQuestionChoice = {
  id: string;
  label: string;
};

export type AgentQuestion = {
  id: string;
  cardId: string;
  prompt: string;
  choices: AgentQuestionChoice[];
  blocking: boolean;
  status: string;
  answer: string | null;
};

export type CardWorktree = {
  cardId: string;
  branch: string;
  path: string;
  headCommit: string;
  dirty: boolean;
};
