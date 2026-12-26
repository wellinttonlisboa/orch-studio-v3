import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { KnowledgeFeature } from "@/presentation/features/knowledge/KnowledgeFeature";

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    knowledge: {
      kind: "test",
      listAdrs: vi.fn(async () => []),
      createAdr: vi.fn(),
      updateAdr: vi.fn(),
      deleteAdr: vi.fn(),
      listRules: vi.fn(async () => []),
      createRule: vi.fn(),
      updateRule: vi.fn(),
      deleteRule: vi.fn(),
      listMemories: vi.fn(async () => []),
      createMemory: vi.fn(),
      updateMemory: vi.fn(),
      deleteMemory: vi.fn(),
    },
  }),
}));

vi.mock("@/application/useCases/useActiveProject", () => ({
  useActiveProject: () => ({ activeProjectId: null }),
}));

function renderKnowledge() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <KnowledgeFeature />
    </QueryClientProvider>,
  );
}

describe("KnowledgeFeature", () => {
  it("renders translated knowledge section and project hint", () => {
    renderKnowledge();
    expect(screen.getByRole("heading", { name: "Knowledge" })).toBeInTheDocument();
    expect(
      screen.getByText("Architecture decisions, rules, and durable memories"),
    ).toBeInTheDocument();
    expect(screen.getByText("Set an active project to manage knowledge.")).toBeInTheDocument();
  });
});
