import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { StepBar } from "@/presentation/components/ui/step-bar";

describe("StepBar", () => {
  it("renders nine journey step dots", () => {
    const steps = [
      { step: "refinement" as const, status: "completed" as const },
      { step: "analysis" as const, status: "active" as const },
    ];
    const { container } = render(
      <StepBar steps={steps} stepLabel={(step) => step} currentStep="analysis" />,
    );
    expect(container.querySelectorAll("[data-slot='step-bar'] span").length).toBe(9);
  });
});
