import { describe, expect, it } from "vitest";
import { pipelineDurationLabel } from "@/presentation/features/ide/pipelineDurationLabel";

describe("pipelineDurationLabel", () => {
  it("formats minutes and hours with Intl", () => {
    expect(pipelineDurationLabel(12 * 60_000, "en")).toMatch(/12/);
    expect(pipelineDurationLabel(78 * 60_000, "en")).toMatch(/1/);
    expect(pipelineDurationLabel(78 * 60_000, "pt-BR")).toMatch(/1/);
  });
});
