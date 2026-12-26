import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { StageBar } from "@/presentation/components/ui/stage-bar";

describe("StageBar", () => {
  it("renders one dot per stage and names the current one", () => {
    render(
      <StageBar
        stages={[
          { stage: "specify", progress: "completed" },
          { stage: "analysis", progress: "active" },
        ]}
        stageLabel={(stage) => stage}
        currentStage="analysis"
      />,
    );
    const bar = screen.getByRole("list", { name: "analysis" });
    expect(bar.querySelectorAll("span")).toHaveLength(9);
  });
});
