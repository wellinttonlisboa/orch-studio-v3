import { expect, it } from "vitest";
import { monotonePath } from "@/presentation/features/home/monotonePath";

it("draws a cubic that stays on a rising cumulative line", () => {
  const path = monotonePath([
    { x: 0, y: 10 },
    { x: 10, y: 10 },
    { x: 20, y: 4 },
    { x: 30, y: 2 },
  ]);
  expect(path.startsWith("M0.00,10.00C")).toBe(true);
  expect(path.includes("L")).toBe(false);
  expect(path.endsWith("30.00,2.00")).toBe(true);
});
