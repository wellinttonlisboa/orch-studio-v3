import { expect, it } from "vitest";
import { marksUntil } from "@/domain/usage/chartScale";

it("marks are round and reach the largest value", () => {
  expect(marksUntil(5.2)).toEqual([0, 2, 4, 6]);
  expect(marksUntil(8)).toEqual([0, 5, 10]);
  expect(marksUntil(0.3)).toEqual([0, 0.1, 0.2, 0.3]);
  expect(marksUntil(4_100_000)).toEqual([0, 2_000_000, 4_000_000, 6_000_000]);
  expect(marksUntil(0)).toEqual([0, 1]);
});
