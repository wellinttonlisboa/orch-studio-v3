/** Planner recommendation for the next orchestration step. */
export type NextCardActivity =
  | { kind: "scaffold_spec" }
  | { kind: "run_skill"; phase: string; skillName: string; promptSummary: string }
  | { kind: "await_human_gate"; gate: string }
  | { kind: "test_run" }
  | { kind: "code_scan" }
  | { kind: "trigger_auto_fix"; reason: string }
  | { kind: "ready_for_review" }
  | { kind: "record_homolog_deployment" }
  | { kind: "complete_homolog_validation" }
  | { kind: "promote_to_production" }
  | { kind: "record_production_deployment" }
  | { kind: "complete_release" }
  | { kind: "complete" }
  | { kind: "wait_for_agent_slot" };

/** Reconciliation snapshot for the card journey UI. */
export interface CardReconcile {
  phase: string;
  activePhases: string[];
  skippedPhases: string[];
  hasSpec: boolean;
  hasPlan: boolean;
  hasTasks: boolean;
  hasPrompts: boolean;
  pendingGate: string | null;
  nextActivity: NextCardActivity;
}
