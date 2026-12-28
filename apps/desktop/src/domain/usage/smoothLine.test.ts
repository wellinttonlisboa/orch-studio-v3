import { expect, it } from "vitest";
import { smoothLine } from "@/domain/usage/smoothLine";

it("goes through every point and never beyond two neighbours", () => {
  const heights = [0, 0, 8, 1, 1, 9];
  const path = smoothLine(heights.map((y, x) => ({ x, y })));
  const parts = path.split("C").map((own) => own.replace("M", "").split(" ").map(Number));
  expect(parts.map((own) => own.at(-1))).toEqual(heights);
  parts.slice(1).forEach((own, place) => {
    const ends = [heights[place] ?? 0, heights[place + 1] ?? 0];
    for (const y of [own[1] ?? 0, own[3] ?? 0]) {
      expect(y).toBeGreaterThanOrEqual(Math.min(...ends));
      expect(y).toBeLessThanOrEqual(Math.max(...ends));
    }
  });
  expect(smoothLine([])).toBe("");
});
