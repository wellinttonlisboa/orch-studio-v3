import { describe, expect, it } from "vitest";
import { resolveDefaultFeatureScope } from "@/domain/scope/featureScope";

describe("resolveDefaultFeatureScope", () => {
  it("defaults to project when an active project exists", () => {
    expect(resolveDefaultFeatureScope(true)).toBe("project");
  });

  it("defaults to global when no active project", () => {
    expect(resolveDefaultFeatureScope(false)).toBe("global");
  });
});
