import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { CardReviewReport, ReviewFinding } from "@/domain/board/cardReview";
import { ReviewPanel } from "@/presentation/features/card-journey/review/ReviewPanel";

const finding = (id: string, change: Partial<ReviewFinding> = {}): ReviewFinding => ({
  id,
  severity: "major",
  message: `Problem ${id}`,
  explanation: "",
  suggestion: "",
  reference: "",
  resolved: false,
  ...change,
});

const report = (change: Partial<CardReviewReport> = {}): CardReviewReport => ({
  verdict: "pending",
  verdictNotes: "",
  findings: [],
  testResults: [],
  codeReviewed: true,
  codeReviewSummary: "",
  fileDiffs: [],
  autoFix: { iteration: 0, maxIterations: 3 },
  testsCollected: true,
  scanCollected: true,
  verdictApproved: false,
  hasReviewMarkdown: true,
  testPassRate: 1,
  openBlockers: 0,
  openMajors: 0,
  ...change,
});

const getReviewReport = vi.fn();
const triggerAutoFix = vi.fn(async () => ({ id: "run", status: "running" }));
const dismissFinding = vi.fn(async () => undefined);
const stages = [{ stage: "review", agent: { providerSlug: "claude_code" } }];
const agents = [
  { kind: "claude_code", displayName: "Claude Code", installed: true },
  { kind: "codex", displayName: "Codex", installed: true },
];

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    cardOrchestration: { kind: "test", getReviewReport, triggerAutoFix, dismissFinding },
  }),
}));
vi.mock("@/application/useCases/agentProfile/useStageAgents", () => ({
  useStageAgents: () => ({ data: { stages } }),
}));
vi.mock("@/application/useCases/useDetectedAgents", () => ({
  useDetectedAgents: () => ({ data: { agents } }),
}));

const onOnceChange = vi.fn();
const onFixing = vi.fn();
const runs = [{ run: { stage: "implement", providerSlug: "claude_code" } }];

function show(running = false) {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <ReviewPanel
        projectId="p"
        cardId="c"
        runs={runs as never}
        running={running}
        once={{ profileSlug: null, providerSlug: null }}
        onOnceChange={onOnceChange}
        onReview={vi.fn()}
        onFixing={onFixing}
      />
    </QueryClientProvider>,
  );
}

describe("ReviewPanel", () => {
  beforeEach(() => vi.clearAllMocks());

  it("holds the verdict while something serious is open", async () => {
    const line = { filePath: "src/a.ts", line: 42, reference: "security" };
    getReviewReport.mockResolvedValue(
      report({ findings: [finding("review-1", line)], openMajors: 1 }),
    );
    show();
    const row = await screen.findByTestId("card-review-finding-review-1");
    expect(within(row).getByText("src/a.ts:42")).toBeInTheDocument();
    expect(row).toHaveTextContent("Security");
    expect(screen.getByTestId("card-review-approve-verdict")).toBeDisabled();
    fireEvent.click(screen.getByTestId("card-review-fix-all"));
    await waitFor(() => expect(triggerAutoFix).toHaveBeenCalledWith("p", "c", []));
    await waitFor(() => expect(onFixing).toHaveBeenCalled());
  });

  it("leaves a finding out only with a reason", async () => {
    getReviewReport.mockResolvedValue(report({ findings: [finding("review-1")], openMajors: 1 }));
    show();
    fireEvent.click(await screen.findByRole("button", { name: "Dismiss" }));
    const form = screen.getByRole("dialog");
    const send = within(form).getByRole("button", { name: "Dismiss" });
    expect(send).toBeDisabled();
    fireEvent.change(within(form).getByRole("textbox"), { target: { value: "The API does it" } });
    fireEvent.click(send);
    await waitFor(() =>
      expect(dismissFinding).toHaveBeenCalledWith("p", "c", "review-1", "The API does it"),
    );
  });

  it("suggests another reviewer than the author", async () => {
    getReviewReport.mockResolvedValue(report());
    show();
    fireEvent.click(await screen.findByTestId("card-review-other"));
    expect(onOnceChange).toHaveBeenCalledWith({ profileSlug: null, providerSlug: "codex" });
    expect(screen.getByTestId("card-review-approve-verdict")).toBeEnabled();
  });

  it("tells that an answer without findings is not a review", async () => {
    getReviewReport.mockResolvedValue(
      report({ codeReviewed: false, codeReviewSummary: "It looks good." }),
    );
    show();
    expect(await screen.findByText("It looks good.")).toBeInTheDocument();
    expect(screen.getByText(/without telling its findings/)).toBeInTheDocument();
  });
});
