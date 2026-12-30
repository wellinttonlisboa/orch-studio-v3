import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, expect, it, vi } from "vitest";
import "@/i18n";
import type { Project } from "@/domain/project/project";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { NewRequestDialog } from "@/presentation/features/mission-control/NewRequestDialog";
import { useUiStore } from "@/stores/uiStore";

vi.mock("@tanstack/react-router", () => ({
  Link: ({ children }: { children: ReactNode }) => <a href="/there">{children}</a>,
  useNavigate: () => vi.fn(),
}));

const shop: Project = {
  id: "shop",
  displayName: "Shop",
  path: "/code/shop",
  favorite: false,
  stackTags: [],
  healthStatus: "ready",
  icon: null,
  archivedAtUnixMs: null,
};

let ready = true;
const dispatch = vi.fn(async () => ({
  status: "started" as const,
  queued: null,
  cardId: null,
  sessionId: "talk",
  runId: "run-1",
}));

const gateways = {
  project: {
    kind: "http",
    listProjects: async () => [shop],
    listProjectsHub: async () => [
      {
        id: "shop",
        displayName: "Shop",
        path: "/code/shop",
        git: { currentBranch: "main" },
      },
    ],
  },
  agent: {
    kind: "http",
    detectInstalledAgents: async () => ({
      agents: [
        {
          kind: "claude_code",
          displayName: "Claude Code",
          executablePath: "/bin/claude",
          version: "1.0",
          installed: true,
          capabilityProfile: {
            capabilities: {
              hooks: true,
              tokenStream: true,
              terminal: true,
              ruleSync: true,
              mcp: true,
              headless: true,
              images: true,
            },
            source: "declared_fallback",
            probedAt: null,
          },
        },
      ],
    }),
    subscribeAgentsChanged: () => () => {},
  },
  agentProfile: {
    kind: "http",
    listProviderModelCatalog: async () => [
      {
        providerId: "claude_code",
        providerLabel: "Claude Code",
        models: [
          {
            modelId: "default",
            label: "default",
            supportedReasoningEfforts: ["low", "medium", "high", "max"],
          },
          {
            modelId: "opus",
            label: "Claude Opus",
            supportedReasoningEfforts: ["low", "medium", "high", "max"],
          },
        ],
      },
    ],
  },
  usage: {
    kind: "http",
    getPlanLimits: async () => [],
    getUsagePrivacySettings: async () => ({ quotaPollingEnabled: false }),
  },
  agentRun: {
    kind: "http",
    listWorkingAgents: async () => [],
    subscribeActivity: () => () => {},
  },
  requestQueue: {
    kind: "http",
    listQueued: async () => [],
    dispatch,
    preflight: async () =>
      ready ? { ready: true, code: null } : { ready: false, code: "session.copy_needs_commit" },
  },
  projectWorkspace: {
    kind: "http",
    listWorkspaces: async () => [{ id: "sansys", name: "Sansys", projectIds: ["shop", "pay"] }],
  },
  initiative: {
    kind: "http",
    createInitiative: async () => ({ id: "INIT-1" }),
  },
};

vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function show() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <TooltipProvider>
        <NewRequestDialog open projectId="shop" onOpenChange={() => {}} />
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  ready = true;
  dispatch.mockClear();
  useUiStore.setState({ activeProjectId: "shop" });
});

it("opens as Chat and keeps Send disabled until there is a prompt", async () => {
  show();
  const dialog = await screen.findByTestId("new-request");
  expect(dialog).toBeVisible();
  expect(dialog.className).toContain("h-[min(660px,calc(100vh-2rem))]");
  expect(screen.getByText("What should the agent do?")).toBeVisible();
  expect(screen.getByRole("button", { name: /Card/ })).toHaveClass("text-left");
  expect(screen.getByRole("button", { name: /Chat/ })).toHaveClass("text-left");
  expect(screen.getByRole("button", { name: /Quick task/ })).toHaveClass("text-left");
  expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();
  fireEvent.change(screen.getByLabelText("Ask anything…"), {
    target: { value: "Explain the payments flow" },
  });
  await waitFor(() => expect(screen.getByRole("button", { name: "Send" })).toBeEnabled());
});

it("keeps the draft when the dialog stays open", async () => {
  show();
  const box = await screen.findByLabelText("Ask anything…");
  fireEvent.change(box, { target: { value: "Keep this draft" } });
  expect(box).toHaveValue("Keep this draft");
});

it("blocks Chat when the project has no commit and keeps the draft", async () => {
  ready = false;
  show();
  fireEvent.change(await screen.findByLabelText("Ask anything…"), {
    target: { value: "Explain the payments flow" },
  });
  expect(await screen.findByTestId("request-chat-needs-commit")).toHaveTextContent(
    "Chat needs at least one commit to create the isolated copy. Card or Quick task can run without a commit.",
  );
  expect(
    screen.getAllByText(
      "Chat needs at least one commit to create the isolated copy. Card or Quick task can run without a commit.",
    ),
  ).toHaveLength(1);
  expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();
  expect(screen.getByLabelText("Ask anything…")).toHaveValue("Explain the payments flow");
  expect(dispatch).not.toHaveBeenCalled();
});
