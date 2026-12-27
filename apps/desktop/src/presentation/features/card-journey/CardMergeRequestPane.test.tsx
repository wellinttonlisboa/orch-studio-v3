import { QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import type { MergeRequestGateway } from "@/application/ports/mergeRequestGateway";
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
  planOfCard: vi.fn<MergeRequestGateway["planOfCard"]>(),
  openOfCard: vi.fn<MergeRequestGateway["openOfCard"]>(),
};
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    mergeRequest,
    issue: {
      kind: "test",
      getCardIssue: async () => ({ page: "https://redmine.example.com/issues/7" }),
    },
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
  uncommittedFiles: 2,
};

async function openDialog() {
  render(
    <QueryClientProvider client={createQueryClient()}>
      <CardMergeRequestPane projectId="p" cardId="c1" />
    </QueryClientProvider>,
  );
  fireEvent.click(await screen.findByTestId("card-open-merge-request"));
}

beforeEach(() => {
  vi.clearAllMocks();
  mergeRequest.planOfCard.mockResolvedValue(plan);
});

describe("CardMergeRequestPane", () => {
  it("opens a draft with the words of the card, and says what stays behind", async () => {
    mergeRequest.openOfCard.mockResolvedValue(87);
    await openDialog();
    expect(await screen.findByText("3 commits go along.")).toBeInTheDocument();
    expect(
      screen.getByText("2 changed files are in no commit and stay behind."),
    ).toBeInTheDocument();
    await waitFor(() => expect(screen.getByLabelText("Title")).toHaveValue("Filter"));
    fireEvent.change(screen.getByLabelText("Title"), { target: { value: "Filter projects" } });
    fireEvent.click(screen.getByTestId("open-merge-request-send"));
    await waitFor(() => expect(screen.queryByTestId("open-merge-request")).toBeNull());
    expect(mergeRequest.openOfCard).toHaveBeenCalledWith("p", "c1", {
      title: "Filter projects",
      description: "By label\n\nIssue: https://redmine.example.com/issues/7",
      targetBranch: "main",
      draft: true,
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
    mergeRequest.planOfCard.mockResolvedValue({ ...plan, commits: null, commitsToSend: 0 });
    await openDialog();
    expect(await screen.findByText(/feat\/a has no commit to bring yet/)).toBeInTheDocument();
    expect(screen.getByTestId("open-merge-request-send")).toBeDisabled();
  });
});
