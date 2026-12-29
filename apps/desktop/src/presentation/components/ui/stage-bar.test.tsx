import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { StageBar } from "@/presentation/components/ui/stage-bar";

describe("StageBar", () => {
  it("renders one dot per stage and names the current one", () => {
    render(
      <StageBar
        stages={[
          { stage: "specify", progress: "completed" },
          { stage: "plan", progress: "active" },
        ]}
        stageLabel={(stage) => stage}
        currentStage="plan"
      />,
    );
    const bar = screen.getByRole("list", { name: "plan" });
    expect(bar.querySelectorAll("span")).toHaveLength(6);
  });
});
