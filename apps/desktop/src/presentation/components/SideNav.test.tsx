import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, expect, it, vi } from "vitest";
import "@/i18n";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { IdeRail } from "@/presentation/features/ide/IdeRail";
import { useLeaveProjectPages } from "@/presentation/hooks/useLeaveProjectPages";
import { useUiStore } from "@/stores/uiStore";

const listProjects = vi.fn();
const navigate = vi.fn();
let pathname = "/projects";
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({ project: { kind: "test", listProjects } }),
}));
vi.mock("@/presentation/features/ide/IdeNeedsYouButton", () => ({
  IdeNeedsYouButton: () => <button type="button" data-testid="needs-you-rail" />,
}));
vi.mock("@tanstack/react-router", () => ({
  Link: ({
    children,
    to,
    ...props
  }: {
    children: ReactNode;
    to: string;
    "aria-label"?: string;
    "data-testid"?: string;
  }) => (
    <a href={to} aria-label={props["aria-label"]} data-testid={props["data-testid"]}>
      {children}
    </a>
  ),
  useNavigate: () => navigate,
  useRouterState: ({ select }: { select: (state: object) => unknown }) =>
    select({ location: { pathname } }),
}));

const project = { id: "p", displayName: "Demo", favorite: false, archivedAtUnixMs: null };

function Shell() {
  useLeaveProjectPages();
  return <IdeRail />;
}

function show() {
  const client = new QueryClient();
  render(
    <QueryClientProvider client={client}>
      <TooltipProvider>
        <Shell />
      </TooltipProvider>
    </QueryClientProvider>,
  );
  return client;
}

beforeEach(() => {
  pathname = "/projects";
  navigate.mockClear();
  useUiStore.setState({ activeProjectId: null, hiddenSidebarNavItemIds: [] });
});

it("keeps Knowledge on the rail even when no project is open", async () => {
  listProjects.mockResolvedValue([]);
  const client = show();
  await waitFor(() => expect(listProjects).toHaveBeenCalled());
  expect(screen.getByTestId("sidebar-nav-knowledge")).toBeTruthy();
  expect(screen.getByTestId("sidebar-nav-missionControl")).toBeTruthy();
  expect(screen.queryByTestId("sidebar-nav-board")).toBeNull();

  listProjects.mockResolvedValue([project]);
  await act(() => client.invalidateQueries());
  await waitFor(() => expect(screen.getByTestId("sidebar-nav-board")).toBeTruthy());
  expect(screen.getByTestId("sidebar-nav-knowledge")).toBeTruthy();

  listProjects.mockResolvedValue([{ ...project, archivedAtUnixMs: 1 }]);
  await act(() => client.invalidateQueries());
  await waitFor(() => expect(screen.queryByTestId("sidebar-nav-board")).toBeNull());
  expect(screen.getByTestId("sidebar-nav-knowledge")).toBeTruthy();
  expect(navigate).not.toHaveBeenCalled();
});

it("leaves the page of a project when none is left", async () => {
  pathname = "/board/c1";
  listProjects.mockResolvedValue([]);
  show();
  await waitFor(() => expect(navigate).toHaveBeenCalledWith({ to: "/", replace: true }));
});
