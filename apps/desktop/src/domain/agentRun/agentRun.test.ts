import { describe, expect, it } from "vitest";
import { type AgentUsage, sumUsage } from "@/domain/agentRun/agentRun";

const usage = (own: Partial<AgentUsage>): AgentUsage => ({
  inputTokens: null,
  cachedInputTokens: null,
  outputTokens: null,
  reasoningTokens: null,
  costUsd: null,
  coverage: "unavailable",
  ...own,
});

describe("sumUsage", () => {
  it("adds what was told and never invents a zero", () => {
    const total = sumUsage([
      usage({ inputTokens: 10, outputTokens: 1, coverage: "complete" }),
      usage({ inputTokens: 5, coverage: "partial" }),
      usage({}),
    ]);
    expect(total).toMatchObject({ inputTokens: 15, outputTokens: 1, costUsd: null });
    expect(total.coverage).toBe("partial");
    expect(sumUsage([]).coverage).toBe("unavailable");
  });
});
