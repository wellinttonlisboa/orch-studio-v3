import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { SprintsFeature } from "@/presentation/features/sprints/SprintsFeature";

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    sprint: {
      kind: "test",
      listSprints: vi.fn(async () => []),
      createSprint: vi.fn(),
      updateSprint: vi.fn(),
      deleteSprint: vi.fn(),
      getSprintReport: vi.fn(),
    },
  }),
}));

vi.mock("@/application/useCases/useActiveProject", () => ({
  useActiveProject: () => ({ activeProjectId: null }),
}));

function renderSprints() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <SprintsFeature />
    </QueryClientProvider>,
  );
}

describe("SprintsFeature", () => {
  it("renders translated sprint section and tabs", () => {
    renderSprints();
    expect(screen.getByRole("heading", { name: "Sprints" })).toBeInTheDocument();
    expect(
      screen.getByText("Plan project iterations or cross-workspace global sprints"),
    ).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Project sprints" })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Global sprints" })).toBeInTheDocument();
    expect(
      screen.getByText("Set an active project to manage project sprints."),
    ).toBeInTheDocument();
  });
});
