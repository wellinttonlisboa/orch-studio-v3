import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { UsageReportInput } from "@/application/ports/usageGateway";
import type { PlanLimits } from "@/domain/usage/planLimits";
import type { CliHistoryPermission, UsageAmount, UsageReport } from "@/domain/usage/usageReport";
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
  getReport: vi.fn(async (_: UsageReportInput) => report),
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
const gateways = {
  usage,
  project: {
    kind: "http",
    listProjects: async () => [{ id: "demo", displayName: "Demo", archivedAtUnixMs: null }],
  },
  board: { kind: "http", getBoard: async () => ({ cards: [{ id: "a", title: "Export report" }] }) },
  agent: {
    kind: "http",
    detectInstalledAgents: async () => ({ agents: [] }),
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
  render(<QueryClientProvider client={client}>{children}</QueryClientProvider>);
}

beforeEach(() => {
  vi.clearAllMocks();
  useUiStore.setState({ activeProjectId: "demo" });
  limits = [week("claude_code", 71)];
  report = {
    total: amount(12.5),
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
    history: { permission: "not_asked", reading: false, sessions: 0, readAtUnixMs: null },
  };
});

describe("the usage screen", () => {
  it("opens on the project, with its work by cost", async () => {
    show();
    const cards = await screen.findByTestId("usage-by-card");
    await within(cards).findByText("Export report");
    const rows = within(cards).getAllByRole("listitem");
    expect(rows.map((own) => own.textContent)).toEqual([
      "Export report$8.00",
      "Conversations 1$3.50",
      "Removed card$1.00",
    ]);
    expect(usage.getReport).toHaveBeenCalledWith({ period: "30d", projectId: "demo" });
    expect(screen.queryByTestId("cli-history-notice")).toBeNull();
    fireEvent.click(screen.getByTestId("usage-period-7d"));
    await waitFor(() =>
      expect(usage.getReport).toHaveBeenCalledWith({ period: "7d", projectId: "demo" }),
    );
  });

  it("the arrows tell each column of the chart", async () => {
    show();
    const chart = within(await screen.findByTestId("usage-chart")).getByRole("group");
    fireEvent.keyDown(chart, { key: "ArrowLeft" });
    const tip = screen.getByTestId("usage-chart-tip");
    // In the order of the colors, whatever the order that they come in.
    expect(tip.textContent).toMatch(/\$12\.50claude_code\$10\.00codex_cli\$2\.50$/);
    fireEvent.click(screen.getByTestId("usage-metric-tokens"));
    fireEvent.keyDown(chart, { key: "ArrowRight" });
    expect(screen.getByTestId("usage-chart-tip").textContent).toContain("900");
  });

  it("says what is missing from the numbers", async () => {
    report.gaps = [
      { kind: "silent_runs", provider: "kiro", runs: 4 },
      { kind: "unknown_price", model: "brand-new", tokens: 120_000 },
    ];
    show();
    const gaps = await screen.findByTestId("usage-gaps");
    expect(gaps.textContent).toContain("$12.50 is partial");
    expect(gaps.textContent).toContain("4 runs of kiro did not tell");
    expect(gaps.textContent).toContain("brand-new is not known: 120K tokens");
    expect(within(screen.getByTestId("usage-totals")).getByText("Partial")).toBeTruthy();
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
    expect(rows[1]?.textContent).toMatch(/Demo.*25%$/);
    expect(rows[2]?.textContent).toMatch(/^Other folders.*100%$/);
    fireEvent.click(within(table).getByRole("button", { name: "Demo" }));
    await screen.findByTestId("usage-by-card");
  });

  it("warns of a plan that ends too early, and helps to sign in", async () => {
    limits.push({ ...week("codex_cli", 0), plan: null, state: "signed_out", windows: [] });
    show();
    const claude = await screen.findByTestId("plan-limits-claude_code");
    expect(claude.textContent).toContain("71% used");
    expect(claude.textContent).toContain("Above the pace");
    const codex = screen.getByTestId("plan-limits-codex_cli");
    fireEvent.click(within(codex).getByRole("button", { name: "Sign in from the terminal" }));
    await waitFor(() => expect(write).toHaveBeenCalledWith("t", "codex login\r"));
    expect(open).toHaveBeenCalledWith({ type: "project", projectId: "demo" });
    fireEvent.click(within(codex).getByRole("button", { name: "Try again" }));
    await waitFor(() => expect(usage.getPlanLimits).toHaveBeenLastCalledWith(true));
  });
});

it("the button of the top bar only warns when a week is ending", async () => {
  limits = [week("claude_code", 85), week("codex_cli", 20)];
  show(<UsagePopover />);
  await screen.findByTestId("usage-popover-near");
  expect(usage.getReport).not.toHaveBeenCalled();
  fireEvent.click(screen.getByTestId("usage-popover"));
  const content = await screen.findByTestId("usage-popover-content");
  await within(content).findByText("$12.50");
  expect(content.textContent).toContain("claude_code85%codex_cli20%");
});
