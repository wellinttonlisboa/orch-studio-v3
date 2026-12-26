import { describe, expect, it } from "vitest";
import {
  mapSpecAnalyzeReport,
  mapSpecArtifactEntry,
  mapToggleSpecTaskResult,
  toSpecArtifactBodyDto,
} from "@/infrastructure/transport/mappers/specKitMapper";

describe("specKitMapper", () => {
  it("maps artifact entry snake_case fields", () => {
    expect(mapSpecArtifactEntry({ relative_path: "spec.md", size_bytes: 42 })).toEqual({
      relativePath: "spec.md",
      sizeBytes: 42,
    });
  });

  it("maps analyze report and finding severities", () => {
    const report = mapSpecAnalyzeReport({
      passed: false,
      unresolved_clarifications: 2,
      findings: [
        { severity: "error", code: "E1", message: "bad" },
        { severity: "warning", code: "W1", message: "warn" },
      ],
    });
    expect(report.passed).toBe(false);
    expect(report.unresolvedClarifications).toBe(2);
    expect(report.findings[0]?.severity).toBe("error");
    expect(report.findings[1]?.severity).toBe("warning");
  });

  it("maps toggle response and serializes artifact body", () => {
    const toggled = mapToggleSpecTaskResult({
      content: "- [x] done",
      summary: { total: 1, completed: 1 },
    });
    expect(toggled.summary.completed).toBe(1);
    expect(toSpecArtifactBodyDto({ relativePath: "plan.md", content: "x" })).toEqual({
      relative_path: "plan.md",
      content: "x",
    });
  });
});
