import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { LiveExecutionPanel } from "@/presentation/features/card-journey/LiveExecutionPanel";

vi.mock("@/app/composition", () => ({
  useGateways: () => ({
    cardOrchestration: {
      kind: "test",
      subscribeRunEvents: () => () => {},
    },
  }),
}));

vi.mock("@/application/useCases/cardOrchestration/useCardLiveRun", () => ({
  useCardLiveRun: () => ({ data: null }),
}));

vi.mock("@/application/useCases/cardOrchestration/useStartCardRun", () => ({
  useStartCardRun: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/cardOrchestration/useStopCardRun", () => ({
  useStopCardRun: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/useDetectedAgents", () => ({
  useDetectedAgents: () => ({
    data: {
      detectedAt: "now",
      agents: [
        {
          kind: "cursor_cli",
          displayName: "Cursor CLI",
          installed: true,
          executablePath: null,
          version: null,
          capabilityProfile: { capabilities: {}, source: "declared_fallback", probedAt: null },
        },
      ],
    },
  }),
}));

function renderPanel() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <LiveExecutionPanel projectId="p1" cardId="c1" />
    </QueryClientProvider>,
  );
}

describe("LiveExecutionPanel", () => {
  it("renders start and stop controls", () => {
    renderPanel();
    expect(screen.getByTestId("live-execution-panel")).toBeInTheDocument();
    expect(screen.getByTestId("live-run-start")).toBeInTheDocument();
    expect(screen.getByTestId("live-run-stop")).toBeInTheDocument();
  });
});
