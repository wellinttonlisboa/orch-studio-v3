import { describe, expect, it } from "vitest";
import { planDocuments } from "@/domain/specKit/planDocuments";

describe("documents of a plan", () => {
  it("come in the order to read them, and the plan is always one", () => {
    const written = ["contracts/invoice.md", "quickstart.md", "spec.md", "plan.md", "research.md"];
    expect(planDocuments(written)).toEqual([
      "plan.md",
      "research.md",
      "contracts/invoice.md",
      "quickstart.md",
    ]);
    expect(planDocuments([])).toEqual(["plan.md"]);
  });
});
