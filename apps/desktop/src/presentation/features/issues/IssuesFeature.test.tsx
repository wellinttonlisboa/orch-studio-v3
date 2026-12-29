import { QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import type { IssueGateway } from "@/application/ports/issueGateway";
import type { Issue, IssueSummary } from "@/domain/issue/issue";
import type { IssueSource } from "@/domain/issue/issueSource";
import { Toaster } from "@/presentation/components/ui/sonner";
import { IssuesFeature } from "@/presentation/features/issues/IssuesFeature";
import "@/i18n";

const navigate = vi.fn();
vi.mock("@tanstack/react-router", () => ({
  Link: ({ children, params }: { children: ReactNode; params?: { cardId: string } }) => (
    <a href={params ? `/board/${params.cardId}` : "/settings"}>{children}</a>
  ),
  useNavigate: () => navigate,
}));

const source: IssueSource = {
  address: "https://redmine.example.com",
  encrypted: true,
  project: { id: 3, name: "Portal" },
  cardLabels: {},
  key: "kept",
  previousAddress: null,
};
const summary = (number: number, own: Partial<IssueSummary> = {}): IssueSummary => ({
  number,
  title: `Issue ${number}`,
  kind: "Defect",
  state: { name: "New", closed: false },
  assignee: null,
  card: null,
  ...own,
});
const whole = (own: IssueSummary): Issue => ({
  ...own,
  page: `https://redmine.example.com/issues/${own.number}`,
  description: `About ${own.number}`,
  priority: null,
  version: null,
  dueDate: null,
  author: "Ana",
  openedAtUnixMs: 0,
  attachments: [],
  comments: [{ id: 1, author: "Rui", text: "Here too", writtenAtUnixMs: 0 }],
});

let list: IssueSummary[];
const issue = {
  kind: "http",
  getSource: vi.fn<IssueGateway["getSource"]>(),
  getFilters: async () => ({
    kinds: [],
    states: [],
    versions: [{ id: 9, name: "2.4" }],
    people: [],
  }),
  search: vi.fn<IssueGateway["search"]>(),
  read: vi.fn<IssueGateway["read"]>(),
  createCard: vi.fn<IssueGateway["createCard"]>(),
};
const board = { kind: "test", deleteCard: vi.fn(async () => undefined) };
const externalLinks = { open: vi.fn(async () => undefined) };
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    issue,
    board,
    externalLinks,
    project: {
      kind: "test",
      listProjects: async () => [{ id: "p", displayName: "demo", archivedAtUnixMs: null }],
    },
    settings: { kind: "test", getAppSettings: async () => ({ developerHandle: "ana" }) },
  }),
}));

function show() {
  render(
    <QueryClientProvider client={createQueryClient()}>
      <IssuesFeature />
      <Toaster />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  list = [summary(1), summary(2, { card: { id: "c2", stage: "implement" } })];
  issue.getSource.mockResolvedValue(source);
  issue.search.mockImplementation(async () => ({ issues: list, total: 2, pageSize: 50 }));
  issue.read.mockImplementation(async (_project, number) =>
    whole(list.find((own) => own.number === number) ?? summary(number)),
  );
  issue.createCard.mockImplementation(async (_project, number) => {
    list = list.map((own) =>
      own.number === number ? { ...own, card: { id: "c1", stage: "specify" } } : own,
    );
    return "c1";
  });
});

describe("IssuesFeature", () => {
  it.each([
    [null, "This project does not have a Redmine yet"],
    [{ ...source, key: "missing" as const }, "Your key is missing"],
    [
      {
        ...source,
        key: "address_changed" as const,
        previousAddress: "https://old.example.com",
      },
      "The address of Redmine changed in Git",
    ],
    [{ ...source, project: null }, "Pick the project of Redmine"],
  ])("says what is missing and asks nothing to the tracker", async (own, title) => {
    issue.getSource.mockResolvedValue(own);
    show();
    expect(await screen.findByText(title)).toBeInTheDocument();
    expect(issue.search).not.toHaveBeenCalled();
  });

  it("turns an issue into a card with one click, and undoes it", async () => {
    show();
    const row = await screen.findByTestId("issue-1");
    fireEvent.click(within(row).getByRole("button", { name: "Turn #1 into a card" }));
    expect(await within(row).findByRole("link", { name: /In / })).toHaveAttribute(
      "href",
      "/board/c1",
    );
    expect(issue.createCard).toHaveBeenCalledWith("p", 1, "ana");
    fireEvent.click(await screen.findByRole("button", { name: "Undo" }));
    await waitFor(() => expect(board.deleteCard).toHaveBeenCalledWith("p", "c1"));
  });

  it("opens the first issue, and the one that is picked", async () => {
    show();
    expect(await screen.findByText("About 1")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Issue 2" }));
    expect(await screen.findByText("About 2")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Open in Redmine" }));
    expect(externalLinks.open).toHaveBeenCalledWith("https://redmine.example.com/issues/2");
  });

  it("asks the tracker for what was typed, once, from the first page", async () => {
    show();
    await screen.findByTestId("issue-1");
    for (const text of ["l", "la", "last"]) {
      fireEvent.change(screen.getByTestId("issues-search"), { target: { value: text } });
    }
    await waitFor(() => expect(issue.search).toHaveBeenCalledTimes(2));
    expect(issue.search.mock.calls[1]?.[1]).toMatchObject({ text: "last", state: "open", page: 0 });
  });

  it("keeps the last list when the tracker does not answer, and says why", async () => {
    show();
    await screen.findByTestId("issue-1");
    issue.search.mockRejectedValue(
      new HttpRequestError("x", 409, { code: "issue.unreachable", subject: "redmine.example.com" }),
    );
    fireEvent.change(screen.getByTestId("issues-search"), { target: { value: "other" } });
    const notice = await screen.findByRole("alert");
    expect(notice).toHaveTextContent("redmine.example.com did not answer");
    expect(notice).toHaveTextContent("Showing the list of");
    expect(screen.getByTestId("issue-1")).toBeInTheDocument();
  });
});
