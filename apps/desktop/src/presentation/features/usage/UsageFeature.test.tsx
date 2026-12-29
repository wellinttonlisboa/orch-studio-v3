import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { UsageReportInput } from "@/application/ports/usageGateway";
import type { PlanLimits } from "@/domain/usage/planLimits";
import type { CliHistoryPermission, UsageAmount, UsageReport } from "@/domain/usage/usageReport";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { UsageFeature } from "@/presentation/features/usage/UsageFeature";
import { UsagePopover } from "@/presentation/features/usage/UsagePopover";
import { useUiStore } from "@/stores/uiStore";

vi.mock("@tanstack/react-router", () => ({
  Link: ({ children }: { children: ReactNode }) => <a href="/there">{children}</a>,
  useRouterState: () => "/usage",
}));

const DAY = 24 * 60 * 60_000;
let report: UsageReport;
let limits: PlanLimits[];

const usage = {
  kind: "http",
  getReport: vi.fn(async (_: UsageReportInput, _fresh?: boolean) => report),
  getPlanLimits: vi.fn(async (_: boolean) => limits),
  answerCliHistory: vi.fn(async (allowed: boolean) => {
    const permission: CliHistoryPermission = allowed ? "allowed" : "refused";
    report = { ...report, history: { ...report.history, permission } };
  }),
  getUsagePrivacySettings: async () => ({
    redactVaultSecrets: true,
    quotaPollingEnabled: true,
    quotaPollingIntervalSecs: 300,
  }),
};
const write = vi.fn(async () => {});
const open = vi.fn(async () => ({ id: "t" }));
const kiro = { kind: "kiro", displayName: "Kiro", installed: true };
const gateways = {
  usage,
  project: {
    kind: "http",
    listProjects: async () => [{ id: "demo", displayName: "Demo", archivedAtUnixMs: null }],
  },
  board: { kind: "http", getBoard: async () => ({ cards: [{ id: "a", title: "Export report" }] }) },
  agent: {
    kind: "http",
    detectInstalledAgents: async () => ({ agents: [kiro] }),
    subscribeAgentsChanged: () => () => {},
  },
  terminal: { list: async () => [], open, write },
  agentSession: { getAgentSession: vi.fn() },
};
vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function amount(costUsd: number): UsageAmount {
  return { inputTokens: 100, cachedTokens: 300, outputTokens: 50, costUsd, savedUsd: 1 };
}

function week(provider: string, usedPercent: number): PlanLimits {
  const resetsAtUnixMs = Date.now() + 3.5 * DAY;
  const window = { kind: "week", model: null, usedPercent, resetsAtUnixMs } as const;
  const windows = [{ ...window, lengthMinutes: 7 * 24 * 60 }];
  return { provider, plan: "max", state: "known", windows, checkedAtUnixMs: Date.now() };
}

function show(children: ReactNode = <UsageFeature />) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <TooltipProvider>{children}</TooltipProvider>
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  useUiStore.setState({ activeProjectId: "demo" });
  limits = [week("claude_code", 71)];
  report = {
    total: amount(12.5),
    kinds: [
      { kind: "input", tokens: 100, costUsd: 9.5 },
      { kind: "untold", tokens: 0, costUsd: 3 },
    ],
    providers: [
      { id: "claude_code", amount: amount(10), lastUsedAtUnixMs: Date.now() },
      { id: "codex_cli", amount: amount(2.5), lastUsedAtUnixMs: Date.now() - 3 * DAY },
    ],
    buckets: [
      { startsAtUnixMs: Date.now() - DAY, providers: [] },
      {
        startsAtUnixMs: Date.now(),
        providers: [
          { id: "codex_cli", amount: amount(2.5) },
          { id: "claude_code", amount: amount(10) },
        ],
      },
    ],
    cards: [
      { id: "a", amount: amount(8) },
      { id: "removed", amount: amount(1) },
    ],
    conversations: [{ id: "s", amount: amount(3.5) }],
    stages: [{ id: "implement", amount: amount(9) }],
    models: [{ provider: "claude_code", model: "claude-opus-5-6", amount: amount(10) }],
    projects: [
      { projectId: "demo", name: "Demo", amount: amount(10), outsideUsd: 2.5 },
      { projectId: null, name: null, amount: amount(2.5), outsideUsd: 2.5 },
    ],
    gaps: [],
    pricesTakenOn: "2026-12-27",
    history: {
      permission: "not_asked",
      reading: false,
      sessions: 0,
      readAtUnixMs: null,
      accounts: [],
    },
  };
});

describe("the usage screen", () => {
  it("opens on the total and on who made it, the largest first", async () => {
    show();
    const headline = await screen.findByTestId("usage-headline");
    expect(headline.textContent).toMatch(/^\$12\.50At API prices/);
    expect(screen.queryByTestId("usage-partial")).toBeNull();
    const agents = within(screen.getByTestId("usage-by-agent")).getAllByRole("listitem");
    expect(agents.map((own) => own.textContent)).toEqual([
      "claude_code$10.0080% · 450 tokens",
      "codex_cli$2.5020% · 450 tokens",
    ]);
    expect(screen.getByTestId("usage-by-kind").textContent).toContain("Without detail$3.00");
    fireEvent.click(screen.getByTestId("usage-refresh"));
    await waitFor(() => expect(usage.getReport).toHaveBeenCalledWith(expect.anything(), true));
  });

  it("shows the same from one side at a time", async () => {
    show();
    const table = within(await screen.findByTestId("usage-by-model"));
    expect(table.getAllByRole("row")[1]?.textContent).toBe("claude-opus-5-6$10.0080%450");
    fireEvent.click(screen.getByTestId("usage-breakdown-card"));
    const cards = await screen.findByTestId("usage-by-card");
    await within(cards).findByText("Export report");
    const rows = within(cards).getAllByRole("row").slice(1);
    expect(rows.map((own) => own.textContent)).toEqual([
      "Export report$8.0064%450",
      "Conversations 1$3.5028%450",
      "Outside Code Studio$2.5020%—",
      "Removed card$1.008%450",
    ]);
    fireEvent.click(screen.getByTestId("usage-breakdown-day"));
    const days = within(screen.getByTestId("usage-by-day")).getAllByRole("row");
    expect(days).toHaveLength(2);
    expect(days[1]?.textContent).toMatch(/\$10\.00\$2\.50\$12\.50$/);
    expect(usage.getReport).toHaveBeenCalledWith({
      period: "30d",
      projectId: "demo",
      providers: [],
    });
    fireEvent.click(screen.getByTestId("usage-period-7d"));
    await waitFor(() =>
      expect(usage.getReport).toHaveBeenCalledWith({
        period: "7d",
        projectId: "demo",
        providers: [],
      }),
    );
  });

  it("draws a long list a step at a time, by command", async () => {
    report.models = Array.from({ length: 45 }, (_, place) => ({
      provider: "claude_code",
      model: `model-${place}`,
      amount: amount(place),
    }));
    show();
    const table = within(await screen.findByTestId("usage-by-model"));
    expect(table.getAllByRole("row")).toHaveLength(21);
    expect(table.getByTestId("rows-end").textContent).toContain("20 of 45");
    fireEvent.click(table.getByRole("button", { name: "Show 20 more" }));
    fireEvent.click(table.getByRole("button", { name: "Show 5 more" }));
    expect(table.getAllByRole("row")).toHaveLength(46);
    expect(table.queryByTestId("rows-end")).toBeNull();
  });

  it("one filter is for the whole screen", async () => {
    limits.push(week("codex_cli", 20));
    show();
    await screen.findByTestId("usage-headline");
    fireEvent.click(screen.getByTestId("usage-filter"));
    const menu = await screen.findByTestId("usage-filter-menu");
    expect(menu.textContent).toContain("codex_cli450 tokens · used 3 days ago");
    await within(menu).findByTestId("usage-filter-idle-kiro");
    expect(within(menu).queryByRole("button", { name: "Mark all" })).toBeNull();
    // All of them count at first, so a click leaves one out.
    fireEvent.click(within(menu).getByTestId("usage-filter-claude_code"));
    await waitFor(() =>
      expect(usage.getReport).toHaveBeenLastCalledWith({
        period: "30d",
        projectId: "demo",
        providers: ["codex_cli"],
      }),
    );
    expect(screen.getByTestId("usage-filter").textContent).toBe("codex_cli");
    fireEvent.click(within(menu).getByRole("button", { name: "Mark all" }));
    expect(screen.getByTestId("usage-filter").textContent).toBe("All agents");
    fireEvent.click(within(menu).getByTestId("usage-filter-only-codex_cli"));
    fireEvent.click(screen.getByTestId("usage-view-limits"));
    await screen.findByTestId("plan-limits-codex_cli");
    expect(screen.queryByTestId("plan-limits-claude_code")).toBeNull();
  });

  it("the arrows tell each column of the chart", async () => {
    show();
    const chart = within(await screen.findByTestId("usage-chart")).getByRole("group");
    fireEvent.keyDown(chart, { key: "ArrowLeft" });
    const lines = screen.getByTestId("usage-chart").querySelectorAll("path[data-cli]");
    expect(lines).toHaveLength(2);
    const tip = screen.getByTestId("usage-chart-tip");
    // In the order of the colors, whatever the order that they come in.
    expect(tip.textContent).toMatch(/\$12\.50claude_code\$10\.00codex_cli\$2\.50$/);
    fireEvent.click(screen.getByTestId("usage-view-tokens"));
    fireEvent.keyDown(chart, { key: "ArrowRight" });
    expect(screen.getByTestId("usage-chart-tip").textContent).toContain("900");
  });

  it("says what is missing from the numbers", async () => {
    report.gaps = [
      { kind: "silent_runs", provider: "kiro", runs: 4 },
      { kind: "unknown_price", model: "brand-new", tokens: 120_000 },
    ];
    report.history = {
      ...report.history,
      permission: "allowed",
      accounts: [{ provider: "cursor_cli", state: "signed_out", readAtUnixMs: null }],
    };
    show();
    await screen.findByTestId("usage-refresh-silent");
    fireEvent.click(screen.getByTestId("usage-partial"));
    const gaps = await screen.findByTestId("usage-gaps");
    expect(gaps.textContent).toContain("Nothing came from the account of cursor_cli yet");
    expect(gaps.textContent).toContain("4 runs of Kiro did not tell");
    expect(gaps.textContent).toContain("brand-new is not known: 120K tokens");
    const agents = within(screen.getByTestId("usage-by-agent"));
    fireEvent.click(
      agents.getByRole("button", { name: "Sign in from the terminal", hidden: true }),
    );
    await waitFor(() => expect(write).toHaveBeenCalledWith("t", "cursor-agent login\r"));
  });

  it("asks before it reads the history of the CLIs, and then tells what came from outside", async () => {
    show();
    fireEvent.click(await screen.findByTestId("usage-scope-all"));
    const notice = await screen.findByTestId("cli-history-notice");
    expect(screen.queryByText("Outside Code Studio")).toBeNull();
    fireEvent.click(within(notice).getByRole("button", { name: "Allow" }));
    await waitFor(() => expect(screen.queryByTestId("cli-history-notice")).toBeNull());
    expect(usage.answerCliHistory).toHaveBeenCalledWith(true);
    const table = screen.getByTestId("usage-by-project");
    const rows = within(table).getAllByRole("row");
    expect(rows[1]?.textContent).toMatch(/Demo\$10\.00\$2\.5080%450$/);
    expect(rows[2]?.textContent).toMatch(/^Other folders\$2\.50\$2\.5020%450$/);
    fireEvent.click(within(table).getByRole("button", { name: "Demo" }));
    await screen.findByTestId("usage-by-model");
    expect(usage.getReport).toHaveBeenLastCalledWith({
      period: "30d",
      projectId: "demo",
      providers: [],
    });
  });

  it("warns of a plan that ends too early, and helps to sign in", async () => {
    limits.push({ ...week("codex_cli", 0), plan: null, state: "signed_out", windows: [] });
    limits.push({ ...week("gemini_cli", 0), state: "not_told", windows: [] });
    show();
    fireEvent.click(await screen.findByTestId("usage-view-limits"));
    const claude = await screen.findByTestId("plan-limits-claude_code");
    expect(claude.textContent).toContain("71% used");
    expect(claude.textContent).toContain("Above the pace");
    expect(screen.queryByTestId("plan-limits-gemini_cli")).toBeNull();
    await screen.findByText(/^gemini_cli does not tell its limits/);
    const codex = screen.getByTestId("plan-limits-codex_cli");
    fireEvent.click(within(codex).getByRole("button", { name: "Sign in from the terminal" }));
    await waitFor(() => expect(write).toHaveBeenCalledWith("t", "codex login\r"));
    expect(open).toHaveBeenCalledWith({ type: "project", projectId: "demo" });
    fireEvent.click(within(codex).getByRole("button", { name: "Try again" }));
    await waitFor(() => expect(usage.getPlanLimits).toHaveBeenLastCalledWith(true));
  });
});

it("the button of the top bar only warns when a week is ending", async () => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
  limits = [week("claude_code", 85), week("codex_cli", 20)];
  show(<UsagePopover />);
  await screen.findByTestId("usage-popover-near");
  expect(usage.getReport).not.toHaveBeenCalled();
  fireEvent.focus(screen.getByTestId("usage-popover"));
  const hint = await screen.findByRole("tooltip");
  expect(hint.textContent).toBe("Usageclaude_code: 85% of the week used");
  fireEvent.click(screen.getByTestId("usage-popover"));
  const content = await screen.findByTestId("usage-popover-content");
  await within(content).findByText("$12.50");
  expect(content.textContent).toContain("claude_code85%codex_cli20%");
});
