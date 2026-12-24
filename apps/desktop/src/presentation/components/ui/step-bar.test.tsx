import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { CardPhase } from "@/domain/board/cardPhase";
import { StepBar } from "@/presentation/components/ui/step-bar";

describe("StepBar", () => {
  it("renders ten phase dots", () => {
    const active: CardPhase[] = ["specify", "tasks", "implement"];
    const { container } = render(
      <StepBar currentPhase="tasks" activePhases={active} phaseLabel={(phase) => phase} />,
    );
    expect(container.querySelectorAll("[data-slot='step-bar'] span").length).toBe(10);
  });
});
