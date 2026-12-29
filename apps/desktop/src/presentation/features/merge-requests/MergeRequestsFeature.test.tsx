import { QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import type { MergeRequestGateway } from "@/application/ports/mergeRequestGateway";
import type { MergeRequest } from "@/domain/mergeRequest/mergeRequest";
import type { MergeRequestCode } from "@/domain/mergeRequest/mergeRequestCode";
import type { ProjectHost } from "@/domain/mergeRequest/projectHost";
import { MergeRequestReview } from "@/presentation/features/merge-requests/MergeRequestReview";
import { MergeRequestsFeature } from "@/presentation/features/merge-requests/MergeRequestsFeature";
import "@/i18n";

const navigate = vi.fn();
vi.mock("@tanstack/react-router", () => ({
  Link: ({ children, params }: { children: ReactNode; params?: Record<string, unknown> }) => (
    <a href={params ? `/${Object.values(params)[0]}` : "/settings"}>{children}</a>
  ),
  useNavigate: () => navigate,
}));

const host: ProjectHost = {
  address: "https://gitlab.example.com",
  name: "gitlab.example.com",
  encrypted: true,
  path: "team/portal",
  remote: "origin",
  signIn: "cli",
  person: "ana",
  problem: null,
  hasCli: true,
};
const one = (number: number, own: Partial<MergeRequest> = {}): MergeRequest => ({
  number,
  title: `Change ${number}`,
  draft: false,
  state: "open",
  sourceBranch: `feat/${number}`,
  targetBranch: "main",
  author: "Ana",
  pipeline: "failed",
  approvals: { given: 1, left: 1 },
  openThreads: 1,
  conflicts: false,
  updatedAtUnixMs: 0,
  page: `https://gitlab.example.com/team/portal/-/merge_requests/${number}`,
  card: { id: "c1", title: "Filter", stage: "review" },
  description: "About it",
  pipelineFinishedAtUnixMs: null,
  failedJobs: ["test"],
  reviewers: [{ name: "Rui", username: "rui", approved: true, reviewed: true }],
  added: 2,
  removed: 1,
  ...own,
});
const code: MergeRequestCode = {
  files: [
    { path: "src/a.ts", previousPath: null, added: 0, removed: 0, hunks: [], leftOut: true },
    {
      path: "src/b.ts",
      previousPath: null,
      added: 1,
      removed: 0,
      leftOut: false,
      hunks: [[{ kind: "added", oldNumber: null, newNumber: 4, text: "const b = 1;" }]],
    },
  ],
  commits: [{ shortId: "abc", title: "First commit", author: "Ana" }],
  threads: [
    {
      id: "t1",
      place: { path: "src/b.ts", oldLine: null, newLine: 4 },
      waits: true,
      resolved: false,
      notes: [{ author: "Rui", text: "Why this?", writtenAtUnixMs: 0 }],
    },
  ],
  activity: [{ author: "Rui", text: "approved this", atUnixMs: 0 }],
  cut: false,
};

const mergeRequest = {
  kind: "http",
  getHost: vi.fn<MergeRequestGateway["getHost"]>(),
  search: vi.fn<MergeRequestGateway["search"]>(),
  read: vi.fn<MergeRequestGateway["read"]>(),
  readCode: vi.fn<MergeRequestGateway["readCode"]>(),
  askAgent: vi.fn<MergeRequestGateway["askAgent"]>(),
};
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    mergeRequest,
    externalLinks: { open: vi.fn() },
    project: {
      kind: "test",
      listProjects: async () => [{ id: "p", displayName: "demo", archivedAtUnixMs: null }],
    },
  }),
}));

function show(what: ReactNode) {
  render(<QueryClientProvider client={createQueryClient()}>{what}</QueryClientProvider>);
}

beforeEach(() => {
  vi.clearAllMocks();
  mergeRequest.getHost.mockResolvedValue(host);
  mergeRequest.search.mockResolvedValue({
    mergeRequests: [one(87), one(86, { card: null, pipeline: "passed" })],
    next: null,
    counts: { open: 4, mine: 2, toReview: 1 },
  });
  mergeRequest.read.mockImplementation(async (_, number) => one(number));
  mergeRequest.readCode.mockResolvedValue(code);
  mergeRequest.askAgent.mockResolvedValue();
});

describe("MergeRequestsFeature", () => {
  it("lists them with their cards and tells what is missing", async () => {
    show(<MergeRequestsFeature />);
    const row = await screen.findByTestId("merge-request-87");
    expect(within(row).getByText("1 of 2")).toBeInTheDocument();
    expect(within(row).getByRole("link", { name: "Review" })).toHaveAttribute("href", "/c1");
    expect(within(screen.getByTestId("merge-request-86")).getByText("no card")).toBeInTheDocument();
    const details = await screen.findByTestId("merge-request-details");
    expect(await within(details).findByText("1 approval missing")).toBeInTheDocument();
    expect(within(details).getByText("No conflicts with main")).toBeInTheDocument();

    fireEvent.click(screen.getByTestId("merge-requests-view-mine"));
    await waitFor(() =>
      expect(mergeRequest.search).toHaveBeenLastCalledWith("p", { view: "mine", text: "" }, null),
    );
    expect(screen.getByTestId("merge-requests-view-mine")).toHaveTextContent("Mine 2");
  });

  it("asks for a sign-in, and says why a project has none", async () => {
    mergeRequest.getHost.mockResolvedValueOnce({ ...host, signIn: "missing" });
    show(<MergeRequestsFeature />);
    expect(await screen.findByText("Sign in to gitlab.example.com")).toBeInTheDocument();
    expect(mergeRequest.search).not.toHaveBeenCalled();
  });

  it("says when the project lives in another service", async () => {
    const body = { code: "merge_request.not_gitlab", subject: "github.com" };
    mergeRequest.getHost.mockRejectedValue(new HttpRequestError("no", 400, body));
    show(<MergeRequestsFeature />);
    expect(await screen.findByText(/points to github\.com/)).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "See Git" })).toBeInTheDocument();
  });

  it("keeps the last list when the server stops answering", async () => {
    show(<MergeRequestsFeature />);
    await screen.findByTestId("merge-request-87");
    const body = { code: "merge_request.key_refused", subject: "gitlab.example.com" };
    mergeRequest.search.mockRejectedValue(new HttpRequestError("no", 409, body));
    fireEvent.click(screen.getByTestId("merge-requests-view-merged"));
    expect(await screen.findByText(/did not accept your sign-in/)).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Open settings" })).toBeInTheDocument();
    expect(screen.getByTestId("merge-request-87")).toBeInTheDocument();
  });
});

describe("MergeRequestReview", () => {
  it("shows the conversation under its line and asks the agent about it", async () => {
    show(<MergeRequestReview projectId="p" number={87} />);
    const file = await screen.findByTestId("merge-request-file");
    expect(within(file).getByText("const b = 1;")).toBeInTheDocument();
    const thread = within(file).getByTestId("review-thread-t1");
    expect(within(thread).getByText("Why this?")).toBeInTheDocument();
    expect(
      screen.getByText("Asking the agent takes the card back to Implement."),
    ).toBeInTheDocument();
    fireEvent.click(await within(thread).findByRole("button", { name: "Ask the agent" }));
    await waitFor(() => expect(navigate).toHaveBeenCalled());
    expect(mergeRequest.askAgent).toHaveBeenCalledWith("p", 87, { about: "threads", ids: ["t1"] });
    expect(navigate.mock.calls[0]?.[0]).toMatchObject({
      params: { cardId: "c1" },
      search: { tab: "live" },
    });

    fireEvent.click(screen.getByRole("button", { name: /a\.ts/ }));
    expect(screen.getByText(/does not send a change this large/)).toBeInTheDocument();
    fireEvent.click(screen.getByTestId("merge-request-tab-activity"));
    expect(screen.getByText("approved this")).toBeInTheDocument();
  });

  it("asks the agent to solve the pipeline, but only when there is a card", async () => {
    show(<MergeRequestReview projectId="p" number={87} />);
    fireEvent.click(await screen.findByTestId("ask-agent-pipeline"));
    await waitFor(() =>
      expect(mergeRequest.askAgent).toHaveBeenCalledWith("p", 87, { about: "pipeline" }),
    );
  });

  it("asks nobody without a card", async () => {
    mergeRequest.read.mockResolvedValue(one(87, { card: null }));
    show(<MergeRequestReview projectId="p" number={87} />);
    expect(await screen.findByText("The job test stopped it.")).toBeInTheDocument();
    await screen.findByTestId("merge-request-file");
    expect(screen.queryByRole("button", { name: /Ask the agent/ })).not.toBeInTheDocument();
  });
});
