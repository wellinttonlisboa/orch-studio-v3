import { expect, it } from "vitest";
import { costByWeek, deliveriesByWeek } from "@/domain/overview/workOverview";

const DAY = 24 * 60 * 60_000;

it("compares the last seven days with the seven before", () => {
  const now = 100 * DAY;
  const at = [1, 6, 8, 13, 15].map((days) => now - days * DAY);
  expect(deliveriesByWeek(at, now)).toEqual({ now: 2, before: 2 });

  const tokens = { inputTokens: 0, cachedTokens: 0, outputTokens: 0, savedUsd: 0 };
  const days = Array.from({ length: 30 }, (_, place) => ({
    startsAtUnixMs: place * DAY,
    providers: [{ id: "kiro", amount: { ...tokens, costUsd: place >= 23 ? 2 : 1 } }],
  }));
  expect(costByWeek(days)).toEqual({ now: 14, before: 7 });
});
