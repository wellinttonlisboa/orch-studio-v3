import { QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import type { MergeRequestGateway } from "@/application/ports/mergeRequestGateway";
import type { OutgoingFile } from "@/domain/mergeRequest/cardChanges";
import type { MergeRequestSummary } from "@/domain/mergeRequest/mergeRequest";
import { CardMergeRequestPane } from "@/presentation/features/card-journey/CardMergeRequestPane";
import "@/i18n";

vi.mock("@tanstack/react-router", () => ({
  Link: ({ children }: { children: ReactNode }) => <a href="/x">{children}</a>,
}));

// The switch measures itself.
vi.stubGlobal(
  "ResizeObserver",
  class {
    observe() {}
    unobserve() {}
    disconnect() {}
  },
);

const mergeRequest = {
  kind: "http",
  getHost: vi.fn(async () => ({ name: "gitlab.example.com", signIn: "cli" })),
  getOfCard: vi.fn<MergeRequestGateway["getOfCard"]>(async () => null),
  getChanges: vi.fn<MergeRequestGateway["getChanges"]>(),
  readChange: vi.fn<MergeRequestGateway["readChange"]>(),
  sendChanges: vi.fn<MergeRequestGateway["sendChanges"]>(),
  bringBranch: vi.fn<MergeRequestGateway["bringBranch"]>(),
  askAgentAboutCommit: vi.fn<MergeRequestGateway["askAgentAboutCommit"]>(),
  openOfCard: vi.fn<MergeRequestGateway["openOfCard"]>(),
};
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    mergeRequest,
    issue: {
      kind: "test",
      getCardIssue: async () => ({ page: "https://redmine.example.com/issues/7" }),
    },
    cardOrchestration: { kind: "test", getLiveRun: async () => liveRun },
    board: {
      kind: "test",
      getCardJourney: async () => ({ card: { title: "Filter", description: "By label" } }),
    },
  }),
}));

const plan = {
  sourceBranch: "feat/a",
  targetBranch: "main",
  commits: 3,
  commitsToSend: 3,
  commitsToBring: 0,
  files: [] as OutgoingFile[],
};
const file = (path: string, mayHaveSecret = false): OutgoingFile => ({
  path,
  kind: "modified",
  added: 1,
  removed: 0,
  mayHaveSecret,
});
const opened: MergeRequestSummary = {
  number: 87,
  title: "Filter",
  draft: false,
  state: "open",
  sourceBranch: "feat/a",
  targetBranch: "main",
  author: null,
  pipeline: null,
  approvals: { given: 0, left: null },
  openThreads: 0,
  conflicts: false,
  updatedAtUnixMs: 0,
  page: "https://gitlab.example.com/x",
  card: null,
};

let liveRun: { status: string } | null;

function show() {
  render(
    <QueryClientProvider client={createQueryClient()}>
      <CardMergeRequestPane projectId="p" cardId="c1" />
    </QueryClientProvider>,
  );
}

async function openDialog() {
  show();
  fireEvent.click(await screen.findByTestId("card-open-merge-request"));
}

beforeEach(() => {
  vi.clearAllMocks();
  liveRun = null;
  mergeRequest.getOfCard.mockResolvedValue(null);
  mergeRequest.getChanges.mockResolvedValue(plan);
});

describe("CardMergeRequestPane", () => {
  it("opens a draft with the words of the card, and takes what is in no commit", async () => {
    mergeRequest.openOfCard.mockResolvedValue(87);
    const files = [file("a.ts"), file(".env", true)];
    mergeRequest.getChanges.mockResolvedValue({ ...plan, files });
    await openDialog();
    expect(await screen.findByText("3 commits go along.")).toBeInTheDocument();
    expect(screen.getByRole("checkbox", { name: "a.ts" })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: ".env" })).not.toBeChecked();
    await waitFor(() => expect(screen.getByLabelText("Title")).toHaveValue("Filter"));
    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "Filter projects" } });
    fireEvent.click(screen.getByTestId("open-merge-request-send"));
    await waitFor(() => expect(screen.queryByTestId("open-merge-request")).toBeNull());
    expect(mergeRequest.openOfCard).toHaveBeenCalledWith("p", "c1", {
      title: "Filter projects",
      description: "By label\n\nIssue: https://redmine.example.com/issues/7",
      targetBranch: "main",
      draft: true,
      commit: { files: ["a.ts"], message: "Filter projects" },
    });
  });

  it("keeps what was written when GitLab refuses", async () => {
    const body = { code: "merge_request.refused", subject: "Branch is locked" };
    mergeRequest.openOfCard.mockRejectedValue(new HttpRequestError("no", 409, body));
    await openDialog();
    await screen.findByText("3 commits go along.");
    fireEvent.click(screen.getByTestId("open-merge-request-send"));
    expect(await screen.findByRole("alert")).toHaveTextContent("Branch is locked");
    expect(screen.getByTestId("open-merge-request")).toBeInTheDocument();
  });

  it("sends nothing without commits", async () => {
    mergeRequest.getChanges.mockResolvedValue({ ...plan, commits: null, commitsToSend: 0 });
    await openDialog();
    expect(await screen.findByText(/feat\/a has no commit to bring yet/)).toBeInTheDocument();
    expect(screen.getByTestId("open-merge-request-send")).toBeDisabled();
  });

  it("sends what the agent changed after the merge request was opened", async () => {
    mergeRequest.getOfCard.mockResolvedValue(opened);
    mergeRequest.getChanges.mockResolvedValue({ ...plan, files: [file("a.ts"), file("b.ts")] });
    mergeRequest.sendChanges.mockResolvedValue();
    mergeRequest.readChange.mockResolvedValue({
      path: "a.ts",
      previousPath: null,
      added: 1,
      removed: 0,
      leftOut: false,
      hunks: [[{ kind: "added", oldNumber: null, newNumber: 4, text: "const a = 1;" }]],
    });
    show();
    fireEvent.click(await screen.findByTestId("card-review-and-send"));
    fireEvent.click(screen.getByRole("button", { name: "a.ts" }));
    expect(await screen.findByText("const a = 1;")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("checkbox", { name: "b.ts" }));
    expect(screen.getByText("1 of 2 files")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Commit message"), { target: { value: "Fix" } });
    fireEvent.click(screen.getByTestId("send-changes-send"));
    await waitFor(() => expect(screen.queryByTestId("send-changes")).toBeNull());
    expect(mergeRequest.sendChanges).toHaveBeenCalledWith("p", "c1", {
      commit: { files: ["a.ts"], message: "Fix" },
      send: true,
    });
  });

  it("offers the agent what a check of the repository refused", async () => {
    mergeRequest.getOfCard.mockResolvedValue(opened);
    mergeRequest.getChanges.mockResolvedValue({ ...plan, files: [file("a.ts")] });
    const body = { code: "merge_request.commit_refused", subject: "lint: a.ts, line 1" };
    mergeRequest.sendChanges.mockRejectedValue(new HttpRequestError("no", 409, body));
    mergeRequest.askAgentAboutCommit.mockResolvedValue();
    show();
    fireEvent.click(await screen.findByTestId("card-review-and-send"));
    await waitFor(() => expect(screen.getByTestId("send-changes-send")).toBeEnabled());
    fireEvent.click(screen.getByTestId("send-changes-send"));
    expect(await screen.findByText("lint: a.ts, line 1")).toBeInTheDocument();
    fireEvent.click(screen.getByTestId("ask-agent-commit"));
    await waitFor(() => expect(screen.queryByTestId("send-changes")).toBeNull());
    expect(mergeRequest.askAgentAboutCommit).toHaveBeenCalledWith("p", "c1", "lint: a.ts, line 1");
  });

  it("asks to bring first, and sends nothing while the agent works", async () => {
    mergeRequest.getOfCard.mockResolvedValue(opened);
    mergeRequest.getChanges.mockResolvedValue({ ...plan, commitsToBring: 1 });
    mergeRequest.bringBranch.mockResolvedValue();
    show();
    fireEvent.click(await screen.findByTestId("card-bring"));
    await waitFor(() => expect(mergeRequest.bringBranch).toHaveBeenCalledWith("p", "c1"));
    cleanup();

    liveRun = { status: "running" };
    show();
    expect(await screen.findByText("The agent is still working")).toBeInTheDocument();
    expect(screen.queryByTestId("card-bring")).toBeNull();
  });
});
