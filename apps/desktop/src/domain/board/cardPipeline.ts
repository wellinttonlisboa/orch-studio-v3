import type { BoardCard } from "@/domain/board/card";
import type { NextCardActivity } from "@/domain/board/cardReconcile";

export const PIPELINE_STEPS = [
  "specify",
  "plan",
  "tasks",
  "implement",
  "review",
  "release",
  "homolog",
  "production",
] as const;

export type PipelineStep = (typeof PIPELINE_STEPS)[number];

export const PIPELINE_STEP_STATUSES = ["done", "current", "upcoming", "failed", "blocked"] as const;

export type PipelineStepStatus = (typeof PIPELINE_STEP_STATUSES)[number];

export type CardPipelineAttempt = {
  reason: string;
  durationMs: number;
  retried: boolean;
};

export type CardPipelineStep = {
  step: PipelineStep;
  status: PipelineStepStatus;
  actor: string | null;
  durationMs: number | null;
  attempts: CardPipelineAttempt[];
  humanGate: boolean;
};

export type CardPipeline = {
  card: BoardCard;
  steps: CardPipelineStep[];
  completed: number;
  totalDurationMs: number;
  current: PipelineStep | null;
  nextActivity: NextCardActivity;
};

export function isPipelineStep(value: string): value is PipelineStep {
  return (PIPELINE_STEPS as readonly string[]).includes(value);
}

export function isPipelineStepStatus(value: string): value is PipelineStepStatus {
  return (PIPELINE_STEP_STATUSES as readonly string[]).includes(value);
}
