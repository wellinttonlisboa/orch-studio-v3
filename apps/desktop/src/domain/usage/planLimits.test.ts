import { describe, expect, it } from "vitest";
import { type LimitWindow, paceOf, weekOf } from "@/domain/usage/planLimits";

const DAY = 24 * 60 * 60_000;
const NOW = 100 * DAY;

function week(own: Partial<LimitWindow>): LimitWindow {
  return {
    kind: "week",
    model: null,
    usedPercent: 50,
    resetsAtUnixMs: NOW + 3.5 * DAY,
    lengthMinutes: 7 * 24 * 60,
    ...own,
  };
}

describe("paceOf", () => {
  it("tells when a plan ends before it is whole again", () => {
    // Half of the week went by with 70% used: the other 30% last a day and a half.
    expect(paceOf(week({ usedPercent: 70 }), NOW)).toEqual({
      expectedPercent: 50,
      endsAtUnixMs: NOW + 1.5 * DAY,
    });
  });

  it("says nothing of an end that does not come, or cannot be known", () => {
    expect(paceOf(week({ usedPercent: 40 }), NOW)?.endsAtUnixMs).toBeNull();
    expect(paceOf(week({ usedPercent: 0 }), NOW)?.endsAtUnixMs).toBeNull();
    expect(paceOf(week({ usedPercent: 100 }), NOW)?.endsAtUnixMs).toBeNull();
    // A few messages at the beginning are not a pace.
    const beginning = week({ usedPercent: 4, resetsAtUnixMs: NOW + 6.99 * DAY });
    expect(paceOf(beginning, NOW)?.endsAtUnixMs).toBeNull();
    expect(paceOf(week({ resetsAtUnixMs: null }), NOW)).toBeNull();
    expect(paceOf(week({ lengthMinutes: null }), NOW)).toBeNull();
    expect(paceOf(week({ resetsAtUnixMs: NOW - 1 }), NOW)).toBeNull();
  });
});

it("the week that matters is the one nearest to its end", () => {
  const session = week({ kind: "session", lengthMinutes: 300, usedPercent: 99 });
  const model = week({ kind: "week_of_model", model: "Opus", usedPercent: 80 });
  const limits = {
    provider: "claude_code",
    plan: null,
    state: "known",
    checkedAtUnixMs: 0,
  } as const;
  expect(weekOf({ ...limits, windows: [session, week({}), model] })).toBe(model);
  expect(weekOf({ ...limits, windows: [session] })).toBeNull();
});
