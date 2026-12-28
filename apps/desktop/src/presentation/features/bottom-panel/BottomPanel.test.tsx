import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { Terminal, TerminalPlace } from "@/domain/terminal/terminal";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { BottomPanel } from "@/presentation/features/bottom-panel/BottomPanel";
import { BottomPanelProvider } from "@/presentation/features/bottom-panel/bottomPanelContext";
import { PageTabs } from "@/presentation/features/bottom-panel/PageTabs";
import { TerminalToggle } from "@/presentation/features/bottom-panel/TerminalToggle";
import { useUiStore } from "@/stores/uiStore";
import { useWorkbenchStore } from "@/stores/workbenchStore";

let path = "/";
vi.mock("@tanstack/react-router", () => ({ useRouterState: () => path }));
vi.mock("@/presentation/features/bottom-panel/TerminalScreen", () => ({
  TerminalScreen: ({ title }: { title: string }) => <div data-testid="screen">{title}</div>,
}));

let open: Terminal[] = [];
const terminal = {
  list: vi.fn(async () => open),
  open: vi.fn(async (place: TerminalPlace): Promise<Terminal> => {
    const own = make({ id: `terminal-${open.length + 1}`, place });
    open = [...open, own];
    return own;
  }),
  close: vi.fn(async (id: string) => {
    open = open.filter((own) => own.id !== id);
  }),
  write: vi.fn(async () => {}),
};
const projectAction = { run: vi.fn(async () => open[0] as Terminal) };
const gateways = { terminal, projectAction, agentSession: { getAgentSession: vi.fn() } };
vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function make(own: Partial<Terminal>): Terminal {
  return {
    id: "terminal-1",
    place: { type: "project", projectId: "p" },
    folder: "/work/portal",
    shell: "zsh",
    action: null,
    program: null,
    ended: false,
    exitCode: null,
    ...own,
  };
}

function show(withPage = false) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <TooltipProvider>
        <BottomPanelProvider>
          {withPage ? (
            <PageTabs
              tabs={[
                { id: "output", label: "Output" },
                { id: "runs", label: "Runs" },
              ]}
              first="runs"
            >
              {(id) => <p>View of {id}</p>}
            </PageTabs>
          ) : null}
          <BottomPanel />
          <TerminalToggle />
        </BottomPanelProvider>
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

const press = () => fireEvent.keyDown(window, { code: "Backquote", ctrlKey: true });

beforeEach(() => {
  vi.clearAllMocks();
  open = [];
  path = "/";
  useUiStore.setState({ activeProjectId: "p" });
  useWorkbenchStore.setState(useWorkbenchStore.getInitialState());
});

describe("BottomPanel", () => {
  it("opens a terminal with the shortcut, hides it, and brings the same one back", async () => {
    show();
    expect(screen.queryByTestId("bottom-panel")).not.toBeInTheDocument();
    press();
    expect(await screen.findByTestId("screen")).toHaveTextContent("zsh");
    expect(terminal.open).toHaveBeenCalledWith({ type: "project", projectId: "p" });
    press();
    expect(screen.queryByTestId("screen")).not.toBeInTheDocument();
    press();
    expect(screen.getByTestId("screen")).toBeInTheDocument();
    expect(terminal.open).toHaveBeenCalledTimes(1);
  });

  it("opens in the folder of the card where the person is", async () => {
    path = "/board/card-7";
    show();
    press();
    await waitFor(() =>
      expect(terminal.open).toHaveBeenCalledWith({
        type: "card",
        projectId: "p",
        cardId: "card-7",
      }),
    );
  });

  it("asks before it closes a terminal with a program, and only then", async () => {
    open = [make({ id: "a" }), make({ id: "b", program: "pnpm dev" })];
    show();
    fireEvent.click(await screen.findByRole("button", { name: "Close pnpm dev" }));
    expect(terminal.close).not.toHaveBeenCalled();
    fireEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", { name: "Close terminal" }),
    );
    await waitFor(() => expect(terminal.close).toHaveBeenCalledWith("b"));
    fireEvent.click(screen.getByRole("button", { name: "Close zsh" }));
    await waitFor(() => expect(terminal.close).toHaveBeenCalledWith("a"));
    await waitFor(() => expect(screen.queryByTestId("bottom-panel")).not.toBeInTheDocument());
  });

  it("keeps one that failed to be read, and forgets one that the person left", async () => {
    open = [
      make({ id: "left", ended: true, exitCode: 0 }),
      make({ id: "failed", ended: true, exitCode: 3 }),
    ];
    show();
    expect(await screen.findByText("Ended with code 3")).toBeInTheDocument();
    await waitFor(() => expect(terminal.close).toHaveBeenCalledWith("left"));
    expect(terminal.close).not.toHaveBeenCalledWith("failed");
  });

  it("shows two terminals side by side", async () => {
    open = [make({ id: "a", shell: "zsh" }), make({ id: "b", shell: "fish" })];
    show();
    fireEvent.click(await screen.findByRole("button", { name: "Two terminals side by side" }));
    expect(screen.getAllByTestId("screen")).toHaveLength(2);
    fireEvent.click(screen.getByRole("button", { name: "Two terminals side by side" }));
    expect(screen.getAllByTestId("screen")).toHaveLength(1);
  });

  it("puts the views of the page beside the terminals", async () => {
    open = [make({ id: "a" })];
    show(true);
    expect(await screen.findByText("View of runs")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("tab", { name: "Output" }));
    expect(screen.getByText("View of output")).toBeInTheDocument();
    fireEvent.click(await screen.findByRole("tab", { name: /zsh/ }));
    expect(screen.getByTestId("screen")).toBeInTheDocument();
    expect(screen.queryByText(/View of/)).not.toBeInTheDocument();
  });

  it("calls the terminal of an action by its name, stops it, and runs it again", async () => {
    const action = { id: "dev", name: "Server" };
    open = [make({ action, program: "pnpm dev" })];
    show();
    expect(await screen.findByRole("tab", { name: /Server/ })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Stop Server" }));
    await waitFor(() => expect(terminal.write).toHaveBeenCalledWith("terminal-1", "\u0003"));
    cleanup();

    open = [make({ action, ended: true, exitCode: 1 })];
    show();
    fireEvent.click(await screen.findByRole("button", { name: "Open again" }));
    const place = { type: "project", projectId: "p" };
    await waitFor(() => expect(projectAction.run).toHaveBeenCalledWith("p", "dev", place));
    expect(screen.queryByTestId("stop-action")).toBeNull();
  });
});
