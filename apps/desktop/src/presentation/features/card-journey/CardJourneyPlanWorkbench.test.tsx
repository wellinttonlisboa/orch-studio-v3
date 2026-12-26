import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { CardJourneyPlanWorkbench } from "@/presentation/features/card-journey/CardJourneyPlanWorkbench";

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    specKit: { kind: "test" },
    cardOrchestration: { kind: "test" },
  }),
}));

vi.mock("@/application/useCases/specKit/useSpecKitArtifact", () => ({
  useSpecKitArtifact: () => ({ isLoading: false, data: { content: "# Plan" }, isError: false }),
}));

vi.mock("@/application/useCases/specKit/useSaveSpecKitArtifact", () => ({
  useSaveSpecKitArtifact: () => ({ isPending: false, mutateAsync: vi.fn() }),
}));

vi.mock("@/application/useCases/cardOrchestration/useCardReviewReport", () => ({
  useCardReviewReport: () => ({ isLoading: false, data: { fileDiffs: [] } }),
}));

vi.mock("@/presentation/features/card-journey/SpecKitTasksPanel", () => ({
  SpecKitTasksPanel: () => <div data-testid="tasks-stub" />,
}));

vi.mock("@/presentation/features/card-journey/CardWorkbenchDiffPanel", () => ({
  CardWorkbenchDiffPanel: () => <div data-testid="diff-stub" />,
}));

describe("CardJourneyPlanWorkbench", () => {
  it("stacks plan and tasks without nested journey tabs and toggles diff", () => {
    const client = new QueryClient();
    render(
      <QueryClientProvider client={client}>
        <CardJourneyPlanWorkbench projectId="p1" cardId="c1" />
      </QueryClientProvider>,
    );
    expect(screen.getByTestId("card-journey-plan-workbench")).toBeInTheDocument();
    expect(screen.getByTestId("spec-kit-plan-editor")).toBeInTheDocument();
    expect(screen.getByTestId("tasks-stub")).toBeInTheDocument();
    expect(screen.queryByTestId("diff-stub")).not.toBeInTheDocument();
    fireEvent.click(screen.getByTestId("card-journey-plan-diff-toggle"));
    expect(screen.getByTestId("diff-stub")).toBeInTheDocument();
  });
});
