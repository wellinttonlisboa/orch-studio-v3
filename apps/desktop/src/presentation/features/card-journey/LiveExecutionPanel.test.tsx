import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { LiveExecutionPanel } from "@/presentation/features/card-journey/LiveExecutionPanel";

vi.mock("@/application/gateways", () => ({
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

const startRun = vi.fn();

vi.mock("@/application/useCases/cardOrchestration/useStartCardRun", () => ({
  useStartCardRun: () => ({ mutate: startRun, isPending: false }),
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

vi.mock("@/application/useCases/agentProfile/useListProjectAgentProfiles", () => ({
  useListProjectAgentProfiles: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/agentProfile/useStageAgents", () => ({
  useStageAgents: () => ({
    data: {
      defaultProvider: null,
      stages: [
        {
          stage: "implement",
          profileSlug: null,
          providerSlug: null,
          missingProfile: null,
          agent: {
            profileSlug: "implementer",
            profileName: "Implementer",
            providerSlug: "cursor_cli",
            origin: "automatic",
          },
        },
      ],
    },
  }),
}));

function renderPanel() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <LiveExecutionPanel projectId="p1" cardId="c1" stage="implement" />
    </QueryClientProvider>,
  );
}

describe("LiveExecutionPanel", () => {
  it("runs the agent of the stage unless another is picked", () => {
    renderPanel();
    expect(screen.getByTestId("stage-run-agent")).toHaveTextContent("Implementer");
    expect(screen.getByTestId("stage-run-cli")).toHaveTextContent("Cursor CLI");
    expect(screen.getByTestId("live-run-stop")).toBeDisabled();
    fireEvent.click(screen.getByTestId("live-run-start"));
    expect(startRun).toHaveBeenCalledWith({ profileSlug: null, providerSlug: null });
  });
});
