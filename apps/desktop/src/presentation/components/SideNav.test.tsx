import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, expect, it, vi } from "vitest";
import "@/i18n";
import { SideNav } from "@/presentation/components/SideNav";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { useLeaveProjectPages } from "@/presentation/hooks/useLeaveProjectPages";
import { useUiStore } from "@/stores/uiStore";

const listProjects = vi.fn();
const navigate = vi.fn();
let pathname = "/projects";
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({ project: { kind: "test", listProjects } }),
}));
vi.mock("@/presentation/components/NeedsYouNavSection", () => ({
  NeedsYouNavSection: () => null,
}));
vi.mock("@tanstack/react-router", () => ({
  Link: ({ children, to, ...props }: { children: ReactNode; to: string }) => (
    <a href={to} aria-label={(props as { "aria-label"?: string })["aria-label"]}>
      {children}
    </a>
  ),
  useNavigate: () => navigate,
  useRouterState: ({ select }: { select: (state: object) => unknown }) =>
    select({ location: { pathname } }),
}));

const project = { id: "p", displayName: "Demo", favorite: false, archivedAtUnixMs: null };
const WITHOUT = [
  "Overview",
  "Mission Control",
  "Projects",
  "Agents",
  "MCP",
  "Automations",
  "Health",
  "Settings",
];

function Shell() {
  useLeaveProjectPages();
  return <SideNav />;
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
const names = () => screen.getAllByRole("link").map((own) => own.textContent);

beforeEach(() => {
  pathname = "/projects";
  navigate.mockClear();
  useUiStore.setState({ activeProjectId: null, hiddenSidebarNavItemIds: [] });
});

it("shows the rest of the navigation only while there is a project", async () => {
  listProjects.mockResolvedValue([]);
  const client = show();
  await waitFor(() => expect(listProjects).toHaveBeenCalled());
  expect(names()).toEqual(WITHOUT);

  listProjects.mockResolvedValue([project]);
  await act(() => client.invalidateQueries());
  await waitFor(() => expect(names()).toContain("Board"));
  expect(names().length).toBeGreaterThan(WITHOUT.length);

  // One that was put away is not there to work in.
  listProjects.mockResolvedValue([{ ...project, archivedAtUnixMs: 1 }]);
  await act(() => client.invalidateQueries());
  await waitFor(() => expect(names()).toEqual(WITHOUT));
  expect(navigate).not.toHaveBeenCalled();
});

it("leaves the page of a project when none is left", async () => {
  pathname = "/board/c1";
  listProjects.mockResolvedValue([]);
  show();
  await waitFor(() => expect(navigate).toHaveBeenCalledWith({ to: "/", replace: true }));
});
