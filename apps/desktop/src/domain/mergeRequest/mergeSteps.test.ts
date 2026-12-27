import { describe, expect, it } from "vitest";
import { mergeSteps } from "@/domain/mergeRequest/mergeSteps";

describe("mergeSteps", () => {
  it("tells what is missing", () => {
    const steps = mergeSteps({
      draft: true,
      pipeline: "failed",
      conflicts: false,
      approvals: { given: 1, left: 1 },
      openThreads: 3,
    });
    expect(steps.map((own) => `${own.id} ${own.state}`)).toEqual([
      "draft waits",
      "pipeline failed",
      "conflicts done",
      "approvals waits",
      "threads waits",
    ]);
  });

  it("leaves out what the server does not have", () => {
    const steps = mergeSteps({
      draft: false,
      pipeline: null,
      conflicts: false,
      approvals: { given: 0, left: null },
      openThreads: 0,
    });
    expect(steps.map((own) => own.id)).toEqual(["conflicts", "threads"]);
    expect(steps.every((own) => own.state === "done")).toBe(true);
  });
});
