import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import "@/i18n";
import type { AgentStanding, AgentUpdates } from "@/domain/agent/agentUpdate";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { AgentsZone } from "@/presentation/features/agent-updates/AgentsZone";

const codex: AgentStanding = {
  kind: "codex_cli",
  installer: "npm",
  installed: "0.165.0",
  latest: "0.166.0",
  standing: "outdated",
  command: "npm install --global @openai/codex@latest",
  updatesHere: true,
  atWork: 0,
  update: null,
};
const grok: AgentStanding = {
  ...codex,
  kind: "cursor_cli",
  installer: "itself",
  installed: "2026.12.23-045d656",
  latest: "2026.12.27-1a2b3c4",
};
let agents: AgentStanding[];
const told = async (): Promise<AgentUpdates> => ({ checkedAtUnixMs: Date.now(), agents });
const agent = {
  kind: "http",
  detectInstalledAgents: vi.fn(async () => ({
    agents: [
      { kind: "codex_cli", displayName: "Codex", installed: true, version: "codex-cli 0.165.0" },
      { kind: "cursor_cli", displayName: "Grok Build", installed: true, version: "2026.12.23" },
      { kind: "kiro", displayName: "Kiro", installed: false, version: null },
    ],
  })),
  subscribeAgentsChanged: () => () => {},
  getAgentUpdates: vi.fn(told),
  checkAgentUpdates: vi.fn(told),
  askAgentUpdate: vi.fn(told),
  giveUpAgentUpdate: vi.fn(told),
};
vi.mock("@/application/gateways", () => ({ useGateways: () => ({ agent }) }));

function show() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <TooltipProvider>
        <AgentsZone />
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

const row = (kind: string) => screen.findByTestId(`agent-version-${kind}`);

beforeEach(() => {
  vi.clearAllMocks();
  agents = [codex, grok];
});

it("tells the new version of each one, and updates all of them", async () => {
  show();
  expect((await row("codex_cli")).textContent).toContain("0.165.0 → 0.166.0");
  const other = await row("cursor_cli");
  expect(other.textContent).toContain("2026.12.23 → 2026.12.27");
  expect(other.textContent).toContain("Installed by Grok Build itself");
  expect(screen.queryByText("Kiro")).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Update all 2" }));
  await waitFor(() =>
    expect(agent.askAgentUpdate.mock.calls).toEqual([["codex_cli"], ["cursor_cli"]]),
  );
});

it("an update waits, runs, and brings the new version", async () => {
  show();
  agents = [{ ...codex, atWork: 2, update: { state: "waiting", failure: null, output: [] } }];
  fireEvent.click(within(await row("codex_cli")).getByRole("button", { name: "Update" }));
  await within(await row("codex_cli")).findByText("Waits for 2 runs");
  agents = [{ ...codex, update: { state: "running", failure: null, output: ["added 1 package"] } }];
  const output = await screen.findByRole("button", { name: "See output" }, { timeout: 3_000 });
  fireEvent.click(output);
  await within(screen.getByRole("dialog")).findByText("added 1 package");
  agent.detectInstalledAgents.mockClear();
  agents = [{ ...codex, installed: "0.166.0", standing: "up_to_date" }];
  await screen.findByText("Up to date", undefined, { timeout: 3_000 });
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(agent.detectInstalledAgents).toHaveBeenCalled();
});

it("one that failed says why, and can be tried again", async () => {
  const failure = { code: "agent_update.exited", subject: "1" };
  agents = [{ ...codex, update: { state: "failed", failure, output: ["no network"] } }];
  show();
  const own = await row("codex_cli");
  expect(own.textContent).toContain("exit code 1");
  fireEvent.click(within(own).getByRole("button", { name: "Try again" }));
  await waitFor(() => expect(agent.askAgentUpdate).toHaveBeenCalledWith("codex_cli"));
});

it("without an answer it can be checked, and an unknown installation gives the command", async () => {
  const writeText = vi.fn(async () => {});
  vi.stubGlobal("navigator", { ...navigator, clipboard: { writeText } });
  agents = [
    { ...codex, latest: null, standing: "unknown" },
    { ...grok, installer: "unknown", updatesHere: false, command: "cursor-agent update" },
  ];
  show();
  fireEvent.click(within(await row("codex_cli")).getByRole("button", { name: "Check" }));
  await waitFor(() => expect(agent.checkAgentUpdates).toHaveBeenCalled());
  const copy = within(await row("cursor_cli")).getByRole("button", { name: "Copy command" });
  await waitFor(() => expect(copy).toBeEnabled());
  fireEvent.click(copy);
  expect(writeText).toHaveBeenCalledWith("cursor-agent update");
});
