import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { NeedsYouDestination } from "@/domain/needsYou/needsYouDestination";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { NeedsYouNavSection } from "@/presentation/components/NeedsYouNavSection";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";

const snapshot = vi.hoisted(() => ({
  items: [] as NeedsYouItem[],
  destination: { type: "none" } as NeedsYouDestination,
  loading: false,
  total: 0,
}));
const navigate = vi.hoisted(() => vi.fn());

vi.mock("@/application/useCases/useActiveProject", () => ({
  useActiveProject: () => ({ activeProjectId: "p1" }),
}));
vi.mock("@/application/useCases/needsYou/useNeedsYouSnapshot", () => ({
  useNeedsYouSnapshot: () => snapshot,
}));
vi.mock("@tanstack/react-router", () => ({
  useNavigate: () => navigate,
}));
vi.mock("@/presentation/features/notifications/useOpenAttentionItem", () => ({
  useOpenAttentionItem: () => vi.fn(),
}));

const health = (checkId: string): NeedsYouItem => ({
  id: `health:${checkId}`,
  group: "health",
  checkId,
});

function show(collapsed: boolean) {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <TooltipProvider>
        <NeedsYouNavSection collapsed={collapsed} />
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  snapshot.items = [];
  snapshot.destination = { type: "none" };
  snapshot.loading = false;
  snapshot.total = 0;
  navigate.mockReset();
});

describe("NeedsYouNavSection", () => {
  it("shows a muted Inbox and does not route when nothing waits", () => {
    show(true);
    const rail = screen.getByTestId("needs-you-rail");
    expect(rail).toHaveAttribute("aria-label", "You're all caught up");
    expect(rail.querySelector("svg")).toBeTruthy();
    fireEvent.click(rail);
    expect(navigate).not.toHaveBeenCalled();
    expect(screen.queryByText("3")).toBeNull();
  });

  it("shows the waiting count on the rail badge", () => {
    snapshot.items = [health("project_git"), health("agents_md"), health("project_folder")];
    snapshot.destination = { type: "healthProblems" };
    snapshot.total = 3;
    show(true);
    expect(screen.getByTestId("needs-you-rail")).toHaveTextContent("3");
  });

  it("opens health problems when only doctor findings wait", () => {
    snapshot.items = [health("project_git"), health("agents_md")];
    snapshot.destination = { type: "healthProblems" };
    snapshot.total = 2;
    show(true);
    fireEvent.click(screen.getByTestId("needs-you-rail"));
    expect(navigate).toHaveBeenCalledWith({
      to: "/doctor",
      search: { highlight: "problems" },
    });
  });

  it("opens the chooser when the waiting items go to different places", () => {
    snapshot.items = [
      health("project_git"),
      {
        id: "board:approval:c1",
        group: "board",
        cardId: "c1",
        cardTitle: "Add login page",
        reason: "pending_approval",
      },
    ];
    snapshot.destination = { type: "choose" };
    snapshot.total = 2;
    show(true);
    fireEvent.click(screen.getByTestId("needs-you-rail"));
    expect(screen.getByTestId("needs-you-popover")).toBeVisible();
    expect(screen.getByText("Choose what to resolve")).toBeVisible();
    expect(navigate).not.toHaveBeenCalled();
  });

  it("does not route while the sources are loading", () => {
    snapshot.loading = true;
    snapshot.destination = { type: "loading" };
    snapshot.items = [health("project_git")];
    snapshot.total = 1;
    show(true);
    expect(screen.getByTestId("needs-you-rail")).toHaveAttribute("aria-label", "Needs you");
    fireEvent.click(screen.getByTestId("needs-you-rail"));
    expect(navigate).not.toHaveBeenCalled();
  });

  it("makes each source row of the expanded card open that source", () => {
    snapshot.items = [health("project_git"), health("agents_md"), health("project_folder")];
    snapshot.destination = { type: "healthProblems" };
    snapshot.total = 3;
    show(false);
    expect(screen.getByTestId("needs-you-card")).toBeVisible();
    fireEvent.click(screen.getByTestId("needs-you-source-health"));
    expect(navigate).toHaveBeenCalledWith({
      to: "/doctor",
      search: { highlight: "problems" },
    });
  });

  it("caps a large rail count at 9+", () => {
    snapshot.items = Array.from({ length: 12 }, (_, index) => health(`check_${index}`));
    snapshot.destination = { type: "healthProblems" };
    snapshot.total = 12;
    show(true);
    expect(screen.getByTestId("needs-you-rail")).toHaveTextContent("9+");
  });
});
