import { QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import type { CardIssue } from "@/domain/issue/cardIssue";
import { CardIssueChange } from "@/presentation/features/card-journey/CardIssueChange";
import { CardIssuePane } from "@/presentation/features/card-journey/CardIssuePane";
import "@/i18n";

const same: CardIssue = {
  number: 7,
  page: "https://redmine.example.com/issues/7",
  title: "Last page",
  description: "Cut in half",
  state: { name: "New", closed: false },
  unread: null,
  change: null,
  cardWasEdited: false,
};
const changed: CardIssue = {
  ...same,
  change: {
    titleBefore: null,
    descriptionBefore: "Cut",
    newComments: [{ id: 2, author: "Rui", text: "Here too", writtenAtUnixMs: 0 }],
  },
};
const issue = { kind: "test", getCardIssue: vi.fn(), decideChange: vi.fn() };
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({ issue, board: { kind: "test" }, externalLinks: { open: vi.fn() } }),
}));

function show() {
  render(
    <QueryClientProvider client={createQueryClient()}>
      <CardIssueChange projectId="p" cardId="c" />
      <CardIssuePane projectId="p" cardId="c" />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  issue.decideChange.mockImplementation(async () => {
    issue.getCardIssue.mockResolvedValue(same);
  });
});

describe("the issue of a card", () => {
  it("shows what changed, and the card only takes it when the person says so", async () => {
    issue.getCardIssue.mockResolvedValue({ ...changed, cardWasEdited: true });
    show();
    fireEvent.click(await screen.findByRole("button", { name: "See what changed" }));
    expect(screen.getByText("Cut")).toBeInTheDocument();
    expect(screen.getByText("Cut in half")).toBeInTheDocument();
    expect(screen.getByText("Here too")).toBeInTheDocument();
    expect(screen.getByText(/You changed the text of the card here/)).toBeInTheDocument();
    expect(issue.decideChange).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Update the card" }));
    await waitFor(() => expect(screen.queryByTestId("card-issue-change")).toBeNull());
    expect(issue.decideChange).toHaveBeenCalledWith("p", "c", true);
  });

  it("keeps the number and the way to the issue when the tracker cannot be read", async () => {
    issue.getCardIssue.mockResolvedValue({
      ...same,
      title: null,
      state: null,
      unread: { code: "issue.missing_key", subject: "redmine.example.com" },
    });
    show();
    expect(await screen.findByText("#7")).toBeInTheDocument();
    expect(screen.getByText("Your key for redmine.example.com is missing.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open in Redmine" })).toBeInTheDocument();
  });
});
