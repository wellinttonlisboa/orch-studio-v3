import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { AgentItem } from "@/domain/agentRun/agentRun";
import { ChatIdeFeature } from "@/presentation/features/chat-ide/ChatIdeFeature";

vi.mock("@tanstack/react-virtual", () => ({
  useVirtualizer: ({ count }: { count: number }) => ({
    getTotalSize: () => count * 64,
    getVirtualItems: () =>
      Array.from({ length: count }, (_, index) => ({
        index,
        start: index * 64,
        key: index,
        size: 64,
      })),
    measureElement: () => undefined,
    measure: () => undefined,
    resizeItem: () => undefined,
  }),
}));

const stop = vi.fn();
const answer = vi.fn();
const queue = vi.fn();

const items: AgentItem[] = [
  {
    id: "thought",
    parentId: null,
    kind: { type: "reasoning", text: "Checked OutboxDispatcher idempotency invariants" },
    state: "completed",
    output: "",
    request: null,
    startedAtUnixMs: 0,
    finishedAtUnixMs: 4200,
  },
  {
    id: "read",
    parentId: null,
    kind: { type: "file_read", path: "PixRetryPolicy.java" },
    state: "completed",
    output: "",
    request: null,
    startedAtUnixMs: 0,
    finishedAtUnixMs: 400,
  },
  {
    id: "edit",
    parentId: null,
    kind: {
      type: "file_change",
      files: [
        {
          path: "src/main/java/com/veolia/pay/pix/PixRetryPolicy.java",
          kind: "modified",
          added: 48,
          removed: 11,
          lines: [
            { kind: "removed", number: 32, text: "  public Duration nextDelay(int attempt) {" },
            {
              kind: "added",
              number: 32,
              text: "  public Duration nextDelay(int attempt, String idempotencyKey) {",
            },
          ],
        },
      ],
    },
    state: "completed",
    output: "",
    request: null,
    startedAtUnixMs: 0,
    finishedAtUnixMs: 800,
  },
  {
    id: "bash",
    parentId: null,
    kind: { type: "command", command: "mvn test -Dtest=PixRetryPolicyTest", exitCode: 0 },
    state: "completed",
    output: "[INFO] Tests run: 14, Failures: 0, Errors: 0, Skipped: 0 -- Time elapsed: 2.08 s",
    request: null,
    startedAtUnixMs: 0,
    finishedAtUnixMs: 2100,
  },
  {
    id: "ask",
    parentId: null,
    kind: {
      type: "command",
      command: "git fetch origin main && git rebase origin/main",
      exitCode: null,
    },
    state: "in_progress",
    output: "",
    request: {
      ask: { type: "permission", reason: "", forRun: { type: "none" } },
      askedAtUnixMs: 1,
      answer: null,
    },
    startedAtUnixMs: 0,
    finishedAtUnixMs: null,
  },
];

vi.mock("@/application/useCases/board/useCardJourney", () => ({
  useCardJourney: () => ({
    data: {
      card: {
        id: "c1",
        humanId: "CARD-412",
        title: "Pix Automatico retries",
        stage: "implement",
      },
    },
  }),
}));

vi.mock("@/application/useCases/cardOrchestration/useCardRunView", () => ({
  useCardRunView: () => ({
    running: true,
    runs: [],
    shownId: "run-1",
    loading: false,
    pick: vi.fn(),
    output: {
      run: {
        id: "run-1",
        cardId: "c1",
        stage: "implement",
        providerSlug: "claude",
        status: "running",
        takesAnswers: true,
        waitsForPerson: true,
        startedAtUnixMs: 1,
        finishedAtUnixMs: null,
      },
      items,
      usage: {
        inputTokens: null,
        cachedInputTokens: null,
        outputTokens: null,
        reasoningTokens: null,
        costUsd: null,
        coverage: "unavailable",
      },
      context: { beganTokens: 0, usedTokens: 128_000, sizeTokens: 200_000 },
      limit: null,
      model: "opus",
      raw: "",
      failure: null,
    },
  }),
}));

vi.mock("@/application/useCases/cardOrchestration/useCardTaskPrompts", () => ({
  useCardTaskPrompts: () => ({
    data: [
      { id: "T1", title: "Outbox retry event schema", checked: true },
      { id: "T2", title: "Exponential backoff + jitter", checked: true },
      { id: "T3", title: "Idempotency guard on dispatch", checked: true },
      { id: "T4", title: "JUnit 5 + Testcontainers suite", checked: true },
      { id: "T5", title: "Document X-Idempotency-Key header in openapi.yaml", checked: false },
    ],
  }),
}));

vi.mock("@/application/useCases/cardGit/useCardGitStatus", () => ({
  useCardGitStatus: () => ({ data: { humanId: "CARD-412", files: [] } }),
}));

vi.mock("@/application/useCases/chatIde/useCardFollowUps", () => ({
  useCardFollowUps: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/chatIde/useQueueCardFollowUp", () => ({
  useQueueCardFollowUp: () => ({ mutate: queue }),
}));

vi.mock("@/application/useCases/chatIde/useRewriteCardFollowUp", () => ({
  useRewriteCardFollowUp: () => ({ mutate: vi.fn() }),
}));

vi.mock("@/application/useCases/chatIde/useRemoveCardFollowUp", () => ({
  useRemoveCardFollowUp: () => ({ mutate: vi.fn() }),
}));

vi.mock("@/application/useCases/cardOrchestration/useStartCardRun", () => ({
  useStartCardRun: () => ({ mutate: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/cardOrchestration/useStopCardRun", () => ({
  useStopCardRun: () => ({ mutate: stop, isPending: false }),
}));

vi.mock("@/application/useCases/agentRun/useAnswerAgentRequest", () => ({
  useAnswerAgentRequest: () => ({ mutate: answer, isPending: false }),
}));

vi.mock("@/presentation/features/chat-ide/ChatIdeTerminalPane", () => ({
  ChatIdeTerminalPane: () => <div data-testid="chat-ide-pty" />,
}));

vi.mock("@/presentation/hooks/useCliName", () => ({
  useCliName: () => () => "Claude Code",
}));

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    attachedFiles: { read: async () => null },
    cardGit: { kind: "test" },
    projectFiles: { kind: "test", findProjectFiles: async () => [] },
    worktree: { kind: "test", listAdditionalRoots: async () => [] },
    skills: { kind: "test", listSkills: async () => ({ skills: [] }) },
    agentProfile: { kind: "test", listProviderModelCatalog: async () => [] },
    agent: { kind: "test", listDetectedAgents: async () => ({ agents: [] }) },
  }),
}));

vi.mock("@/application/useCases/projectFiles/useFindProjectFiles", () => ({
  useFindProjectFiles: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/worktree/useAdditionalRoots", () => ({
  useAdditionalRoots: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/skills/useSkillsInReach", () => ({
  useSkillsInReach: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/useDetectedAgents", () => ({
  useDetectedAgents: () => ({ data: { agents: [] } }),
}));

vi.mock("@/application/useCases/agentProfile/useProviderModelCatalog", () => ({
  useProviderModelCatalog: () => ({ data: [] }),
}));

function wrap(node: ReactNode) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(<QueryClientProvider client={client}>{node}</QueryClientProvider>);
}

describe("Chat IDE", () => {
  it("renders tool cards, approval, and queues a follow-up while the agent runs", () => {
    wrap(<ChatIdeFeature projectId="p1" cardId="c1" />);
    expect(screen.getByTestId("chat-ide")).toBeVisible();
    expect(screen.getByText("CARD-412 · Pix Automatico retries")).toBeVisible();
    expect(screen.getByText("Thought for 4.2s")).toBeVisible();
    expect(screen.getAllByTestId("chat-ide-context")[0]).toHaveTextContent("64% · 128k/200k");
    expect(screen.getByTestId("chat-ide-read")).toBeVisible();
    expect(screen.getByTestId("chat-ide-edit")).toBeVisible();
    expect(screen.getByTestId("chat-ide-bash")).toBeVisible();
    expect(screen.getByTestId("chat-ide-plan")).toBeVisible();
    expect(screen.getByText("Outbox retry event schema")).toBeVisible();
    expect(screen.getByText("Document X-Idempotency-Key header in openapi.yaml")).toBeVisible();
    expect(screen.getByText(/@@ -32,1 \+32,1 @@/)).toBeVisible();
    expect(screen.getByTestId("chat-ide-approval")).toBeVisible();
    expect(screen.getByTestId("chat-ide-streaming")).toBeVisible();
    fireEvent.click(
      screen.getByTestId("chat-ide-thought").querySelector("button") as HTMLButtonElement,
    );
    expect(screen.getAllByText(/Checked OutboxDispatcher/).length).toBeGreaterThan(1);
    fireEvent.click(screen.getByTestId("chat-ide-allow-once"));
    expect(answer).toHaveBeenCalledWith({
      runId: "run-1",
      itemId: "ask",
      answer: { type: "allow_once" },
    });
    fireEvent.click(screen.getByTestId("chat-ide-stop"));
    expect(stop).toHaveBeenCalled();
    const input = screen.getByTestId("chat-ide-input");
    input.textContent = "Also guard attempt < 1";
    fireEvent.input(input);
    fireEvent.click(screen.getByTestId("chat-ide-send"));
    expect(queue).toHaveBeenCalledWith(
      expect.objectContaining({ content: "Also guard attempt < 1" }),
    );
  });
});
