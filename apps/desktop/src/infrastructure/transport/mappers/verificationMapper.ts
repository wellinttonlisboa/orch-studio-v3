import { parseCardWorkStage } from "@/domain/board/cardStage";
import { parseGateOutcome } from "@/domain/verification/gateOutcome";
import type { VerificationGate } from "@/domain/verification/verificationGate";
import type { GateAttempt, VerificationRun } from "@/domain/verification/verificationRun";
import type {
  GateAttemptDto,
  UpsertVerificationGateBody,
  VerificationGateDto,
  VerificationRunDto,
} from "@/infrastructure/generated/bindings";

function requireStep(raw: string): VerificationGate["stage"] {
  const step = parseCardWorkStage(raw);
  if (!step) {
    throw new Error(`invalid journey step: ${raw}`);
  }
  return step;
}

function requireOutcome(raw: string): GateAttempt["outcome"] {
  const outcome = parseGateOutcome(raw);
  if (!outcome) {
    throw new Error(`invalid gate outcome: ${raw}`);
  }
  return outcome;
}

export function mapVerificationGate(dto: VerificationGateDto): VerificationGate {
  return {
    id: dto.id,
    projectId: dto.project_id,
    stage: requireStep(dto.stage),
    name: dto.name,
    command: dto.command,
    maxAttempts: dto.max_attempts,
    noProgressWindow: dto.no_progress_window,
    timeoutSecs: dto.timeout_secs,
    enabled: dto.enabled,
    blocking: dto.blocking,
    rubricCriteria: dto.rubric_criteria,
    confirmed: dto.confirmed,
  };
}

export function mapGateAttempt(dto: GateAttemptDto): GateAttempt {
  return {
    attemptNumber: dto.attempt_number,
    exitCode: dto.exit_code,
    outputHash: dto.output_hash,
    summaryExcerpt: dto.summary_excerpt,
    durationMs: dto.duration_ms,
    passed: dto.passed,
    outcome: requireOutcome(dto.outcome),
  };
}

export function mapVerificationRun(dto: VerificationRunDto): VerificationRun {
  return {
    runId: dto.run_id,
    cardId: dto.card_id,
    gateId: dto.gate_id,
    stage: requireStep(dto.stage),
    attempts: dto.attempts.map(mapGateAttempt),
    outcome: requireOutcome(dto.outcome),
    startedAtUnixMs: dto.started_at_unix_ms,
    finishedAtUnixMs: dto.finished_at_unix_ms,
  };
}

export function toUpsertVerificationGateBody(
  gate: import("@/domain/verification/verificationGate").UpsertVerificationGateInput,
): UpsertVerificationGateBody {
  return {
    id: gate.id,
    project_id: gate.projectId,
    stage: gate.stage,
    name: gate.name,
    command: gate.command,
    max_attempts: gate.maxAttempts,
    no_progress_window: gate.noProgressWindow,
    timeout_secs: gate.timeoutSecs,
    enabled: gate.enabled,
    blocking: gate.blocking,
    rubric_criteria: gate.rubricCriteria,
  };
}
