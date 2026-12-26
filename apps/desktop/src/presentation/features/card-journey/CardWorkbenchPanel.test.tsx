import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { CardWorkbenchPanel } from "@/presentation/features/card-journey/CardWorkbenchPanel";

vi.mock("@/app/composition", () => ({
  useGateways: () => ({
    specKit: { kind: "test" },
    cardOrchestration: { kind: "test" },
  }),
}));

vi.mock("@/application/useCases/specKit/useSpecKitArtifact", () => ({
  useSpecKitArtifact: () => ({ isLoading: false, data: { content: "# Spec" }, isError: false }),
}));

vi.mock("@/application/useCases/specKit/useSaveSpecKitArtifact", () => ({
  useSaveSpecKitArtifact: () => ({ isPending: false, mutateAsync: vi.fn() }),
}));

vi.mock("@/application/useCases/specKit/useAnalyzeSpecKit", () => ({
  useAnalyzeSpecKit: () => ({ isPending: false, mutateAsync: vi.fn() }),
  useSpecKitAnalyzeReport: () => ({ data: undefined }),
}));

vi.mock("@/application/useCases/cardOrchestration/useCardReviewReport", () => ({
  useCardReviewReport: () => ({ isLoading: false, data: { fileDiffs: [] } }),
}));

vi.mock("@/presentation/features/card-journey/LiveExecutionPanel", () => ({
  LiveExecutionPanel: () => <div data-testid="live-stub" />,
}));

vi.mock("@/presentation/features/card-journey/SpecKitTasksPanel", () => ({
  SpecKitTasksPanel: () => <div data-testid="tasks-stub" />,
}));

describe("CardWorkbenchPanel", () => {
  it("renders workbench tabs including spec and analyze controls", () => {
    const client = new QueryClient();
    render(
      <QueryClientProvider client={client}>
        <CardWorkbenchPanel projectId="p1" cardId="c1" />
      </QueryClientProvider>,
    );
    expect(screen.getByTestId("card-workbench-panel")).toBeInTheDocument();
    expect(screen.getByTestId("card-workbench-tabs")).toBeInTheDocument();
    expect(screen.getByTestId("spec-kit-analyze-run")).toBeInTheDocument();
  });
});
