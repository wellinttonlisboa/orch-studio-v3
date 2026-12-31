import { describe, expect, it } from "vitest";
import { formatPipelineDuration } from "@/domain/ide/formatPipelineDuration";

describe("formatPipelineDuration", () => {
  it("writes minutes and hours the way the pipeline mockup does", () => {
    expect(formatPipelineDuration(12 * 60_000)).toBe("12m");
    expect(formatPipelineDuration(78 * 60_000)).toBe("1h 18m");
  });
});
