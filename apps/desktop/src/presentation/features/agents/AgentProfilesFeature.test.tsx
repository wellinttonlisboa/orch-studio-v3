import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { AgentProfilesFeature } from "@/presentation/features/agents/AgentProfilesFeature";

vi.mock("@/application/useCases/useFeatureScope", () => ({
  useFeatureScope: () => ({
    scope: "global" as const,
    setScope: vi.fn(),
    activeProjectId: null,
    projectLabel: null,
    canUseProjectScope: false,
  }),
}));

vi.mock("@/application/useCases/agentProfile/useProviderModelCatalog", () => ({
  useProviderModelCatalog: () => ({
    data: [
      {
        providerId: "claude_code",
        providerLabel: "Claude Code",
        models: [
          {
            modelId: "sonnet",
            label: "Sonnet",
            supportedReasoningEfforts: ["medium"],
          },
        ],
      },
    ],
  }),
}));

vi.mock("@/application/useCases/agentProfile/useListAgentProfiles", () => ({
  useListAgentProfiles: () => ({
    data: [
      {
        id: "builtin:refiner",
        slug: "refiner",
        name: "Refiner",
        role: "Specification refinement",
        providerId: "claude_code",
        modelId: "sonnet",
        reasoningEffort: "high",
        permissionCeiling: "read_only",
        stageBindings: ["specify"],
        skillIds: [],
        allowedMcpServers: [],
        systemInstructions: null,
        isBuiltin: true,
      },
    ],
  }),
}));

vi.mock("@/application/useCases/agentProfile/useListProjectAgentProfiles", () => ({
  useListProjectAgentProfiles: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/agentProfile/useCreateAgentProfile", () => ({
  useCreateAgentProfile: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/agentProfile/useUpdateAgentProfile", () => ({
  useUpdateAgentProfile: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/agentProfile/useDeleteAgentProfile", () => ({
  useDeleteAgentProfile: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/agentProfile/useSaveProjectAgentOverride", () => ({
  useSaveProjectAgentOverride: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/agentProfile/useClearProjectAgentOverride", () => ({
  useClearProjectAgentOverride: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    skills: {
      kind: "test",
      listGlobalSkills: vi.fn().mockResolvedValue({ skills: [], unreadable: [] }),
    },
    mcp: { kind: "test", listMcpServers: vi.fn().mockResolvedValue([]) },
  }),
}));

function Wrapper({ children }: { children: ReactNode }) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return <QueryClientProvider client={client}>{children}</QueryClientProvider>;
}

describe("AgentProfilesFeature", () => {
  it("renders global scope switcher and role field when editing", () => {
    render(<AgentProfilesFeature />, { wrapper: Wrapper });

    expect(screen.getByTestId("agents-scope-switcher")).toBeInTheDocument();
    fireEvent.click(screen.getByText("Refiner"));
    expect(screen.getByLabelText(/role/i)).toBeInTheDocument();
  });
});
