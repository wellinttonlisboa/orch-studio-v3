import { describe, expect, it } from "vitest";
import type { UsageAmount, UsageReport } from "@/domain/usage/usageReport";
import { usageTodayByProject, usageTodayIsEmpty } from "@/domain/usage/usageTodayByProject";

const zero: UsageAmount = {
  inputTokens: 0,
  cachedTokens: 0,
  outputTokens: 0,
  costUsd: 0,
  savedUsd: 0,
};

const used: UsageAmount = {
  inputTokens: 80_000,
  cachedTokens: 1_000,
  outputTokens: 500,
  costUsd: 0.17,
  savedUsd: 0,
};

function report(partial: Partial<UsageReport>): UsageReport {
  return {
    total: zero,
    kinds: [],
    providers: [],
    buckets: [],
    cards: [],
    conversations: [],
    stages: [],
    models: [],
    projects: [],
    gaps: [],
    pricesTakenOn: "2026-12-30",
    history: {
      permission: "not_asked",
      reading: false,
      sessions: 0,
      readAtUnixMs: null,
      accounts: [],
    },
    ...partial,
  };
}

describe("usageTodayByProject", () => {
  it("is empty only when today's total is zero", () => {
    expect(usageTodayIsEmpty(report({}))).toBe(true);
    expect(usageTodayByProject(report({}), [{ id: "proj1", displayName: "proj1" }])).toEqual([]);
  });

  it("keeps the header total and the project cards on the same usage", () => {
    const today = report({
      total: used,
      projects: [{ projectId: null, name: null, amount: used, outsideUsd: 0.17 }],
    });
    expect(usageTodayIsEmpty(today)).toBe(false);
    expect(usageTodayByProject(today, [{ id: "proj1", displayName: "proj1" }])).toEqual([
      { projectId: "proj1", name: "proj1", amount: used, outsideUsd: 0.17 },
    ]);
  });

  it("still draws a card when the total is used and the project list is missing", () => {
    const today = report({ total: used, projects: [] });
    expect(usageTodayByProject(today, [{ id: "proj1", displayName: "proj1" }])).toEqual([
      { projectId: "proj1", name: "proj1", amount: used, outsideUsd: 0 },
    ]);
  });
});
