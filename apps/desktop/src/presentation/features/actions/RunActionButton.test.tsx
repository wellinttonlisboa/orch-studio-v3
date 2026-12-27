import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { ProjectAction, ProjectActionDraft } from "@/domain/projectAction/projectAction";
import { RunActionButton } from "@/presentation/features/actions/RunActionButton";
import { useUiStore } from "@/stores/uiStore";
import { useWorkbenchStore } from "@/stores/workbenchStore";

vi.mock("@tanstack/react-router", () => ({
  useRouterState: () => "/board/card-7",
  useNavigate: () => vi.fn(),
}));

const dev: ProjectAction = {
  id: "dev",
  owner: "team",
  name: "Server",
  command: "pnpm dev",
  icon: "globe",
  shortcut: 1,
  main: true,
  onNewCopy: false,
  trusted: true,
};
const place = { type: "card", projectId: "p", cardId: "card-7" };
let actions: ProjectAction[] = [];
const projectAction = {
  list: vi.fn(async () => actions),
  save: vi.fn(async (_: string, own: ProjectActionDraft) => {
    actions = [...actions, { ...own, trusted: true }];
  }),
  run: vi.fn(async () => ({ id: "terminal-3" })),
};
const project = {
  trustCommand: vi.fn(async () => {
    actions = actions.map((own) => ({ ...own, trusted: true }));
  }),
};
const gateways = {
  projectAction,
  project,
  terminal: { list: vi.fn(async () => []) },
  agentSession: { getAgentSession: vi.fn() },
};
vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function show() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <RunActionButton projectId="p" />
      <input aria-label="field" />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  vi.clearAllMocks();
  actions = [dev, { ...dev, id: "test", name: "Tests", shortcut: 2, main: false, trusted: false }];
  useUiStore.setState({ activeProjectId: "p" });
  useWorkbenchStore.setState(useWorkbenchStore.getInitialState());
});

describe("RunActionButton", () => {
  it("runs the main action where the person is, and shows its terminal", async () => {
    show();
    fireEvent.click(await screen.findByRole("button", { name: "Run Server" }));
    await waitFor(() => expect(projectAction.run).toHaveBeenCalledWith("p", "dev", place));
    await waitFor(() =>
      expect(useWorkbenchStore.getState().bottomTab).toEqual({
        type: "terminal",
        id: "terminal-3",
      }),
    );
  });

  it("runs by the keyboard, but not while the person writes", async () => {
    show();
    await screen.findByTestId("run-action");
    fireEvent.keyDown(screen.getByLabelText("field"), { code: "Digit1", altKey: true });
    fireEvent.keyDown(window, { code: "Digit9", altKey: true });
    expect(projectAction.run).not.toHaveBeenCalled();
    fireEvent.keyDown(window, { code: "Digit1", key: "¡", altKey: true });
    await waitFor(() => expect(projectAction.run).toHaveBeenCalledWith("p", "dev", place));
  });

  it("shows the command that came with the repository, and runs it once it is trusted", async () => {
    show();
    await screen.findByTestId("run-action");
    fireEvent.keyDown(window, { code: "Digit2", altKey: true });
    expect(await screen.findByText("pnpm dev")).toBeInTheDocument();
    expect(projectAction.run).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Trust and run" }));
    await waitFor(() => expect(projectAction.run).toHaveBeenCalledWith("p", "test", place));
    expect(project.trustCommand).toHaveBeenCalledWith("p", "pnpm dev");
  });

  it("makes the first action", async () => {
    actions = [];
    show();
    fireEvent.click(await screen.findByTestId("new-action"));
    fireEvent.change(screen.getByLabelText("Name"), { target: { value: " Server " } });
    expect(screen.getByRole("button", { name: "Create" })).toBeDisabled();
    fireEvent.change(screen.getByLabelText("Command"), { target: { value: "pnpm dev" } });
    fireEvent.click(screen.getByRole("switch", { name: "Run when a copy is created" }));
    fireEvent.click(screen.getByRole("button", { name: "Only me" }));
    fireEvent.click(screen.getByRole("button", { name: "Create" }));
    expect(await screen.findByRole("button", { name: "Run Server" })).toBeInTheDocument();
    expect(projectAction.save).toHaveBeenCalledWith(
      "p",
      expect.objectContaining({
        name: "Server",
        owner: "person",
        shortcut: 1,
        main: true,
        onNewCopy: true,
      }),
    );
  });
});
