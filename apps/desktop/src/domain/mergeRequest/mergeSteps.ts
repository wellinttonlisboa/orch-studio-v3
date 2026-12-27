import type { MergeRequestSummary } from "@/domain/mergeRequest/mergeRequest";

export type MergeStep = {
  id: "draft" | "pipeline" | "conflicts" | "approvals" | "threads";
  /** `failed` asks for work, `waits` only for time or for somebody. */
  state: "done" | "waits" | "failed";
};

type Facts = Pick<
  MergeRequestSummary,
  "draft" | "pipeline" | "conflicts" | "approvals" | "openThreads"
>;

/** What a merge request needs before it goes in, as far as the app knows. */
export function mergeSteps(own: Facts): MergeStep[] {
  const steps: MergeStep[] = [];
  if (own.draft) {
    steps.push({ id: "draft", state: "waits" });
  }
  if (own.pipeline) {
    const states = {
      passed: "done",
      failed: "failed",
      running: "waits",
      stopped: "waits",
    } as const;
    steps.push({ id: "pipeline", state: states[own.pipeline] });
  }
  steps.push({ id: "conflicts", state: own.conflicts ? "failed" : "done" });
  if (own.approvals.left !== null) {
    steps.push({ id: "approvals", state: own.approvals.left > 0 ? "waits" : "done" });
  }
  steps.push({ id: "threads", state: own.openThreads > 0 ? "waits" : "done" });
  return steps;
}
