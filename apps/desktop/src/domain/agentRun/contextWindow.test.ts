import { describe, expect, it } from "vitest";
import {
  type ContextReading,
  contextFilled,
  contextShares,
  currentContext,
  isNearlyFull,
} from "@/domain/agentRun/contextWindow";

const reading = (
  runId: string,
  beganTokens: number,
  usedTokens: number,
  sizeTokens: number | null = null,
): ContextReading => ({ runId, model: "m", context: { beganTokens, usedTokens, sizeTokens } });

describe("context window", () => {
  it("takes the size from an earlier run while the CLI does not tell it", () => {
    const runs = [reading("a", 10, 20, 100), reading("b", 30, 85)];
    const now = currentContext(runs);
    expect(now).toEqual({ beganTokens: 30, usedTokens: 85, sizeTokens: 100 });
    expect(now && [contextFilled(now), isNearlyFull(now)]).toEqual([0.85, true]);
    const other = { ...reading("b", 30, 85), model: "another" };
    expect(currentContext([reading("a", 10, 20, 100), other])?.sizeTokens).toBeNull();
  });

  it("keeps the last reading when a run tells nothing", () => {
    const silent = { runId: "b", model: null, context: null };
    expect(currentContext([reading("a", 10, 20, 100), silent])?.usedTokens).toBe(20);
    expect(currentContext([silent])).toBeNull();
  });

  it("says what each message added, and puts the small ones together", () => {
    const runs = [reading("a", 38, 40), reading("b", 41, 69), reading("c", 70, 133)];
    expect(contextShares(runs, 4)).toEqual([
      { kind: "message", runId: "c", tokens: 64 },
      { kind: "start", tokens: 38 },
      { kind: "message", runId: "b", tokens: 29 },
      { kind: "message", runId: "a", tokens: 2 },
    ]);
    expect(contextShares(runs, 3).at(-1)).toEqual({ kind: "others", count: 2, tokens: 31 });
  });

  it("begins again after the agent summed the conversation up", () => {
    const runs = [reading("a", 38, 227), reading("sum", 41, 41), reading("b", 42, 50)];
    expect(contextShares(runs, 4)).toEqual([
      { kind: "summary", tokens: 41 },
      { kind: "message", runId: "b", tokens: 9 },
    ]);
  });
});
