import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";
import { CardGitPanel } from "@/presentation/features/card-git/CardGitPanel";

const stage = vi.fn().mockResolvedValue(undefined);
const commit = vi.fn().mockResolvedValue("abc");
const push = vi.fn().mockResolvedValue(undefined);

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    cardGit: {
      kind: "test",
      stage,
      unstage: vi.fn().mockResolvedValue(undefined),
      discard: vi.fn().mockResolvedValue(undefined),
      commit,
      amend: vi.fn().mockResolvedValue("abc"),
      commitAndPush: vi.fn().mockResolvedValue("abc"),
      push,
      pull: vi.fn().mockResolvedValue(undefined),
      fetch: vi.fn().mockResolvedValue(undefined),
      sync: vi.fn().mockResolvedValue(undefined),
      generateMessage: vi.fn().mockResolvedValue("add retry"),
      openPr: vi.fn().mockResolvedValue(12),
    },
  }),
}));

const status: CardGitStatus = {
  cardId: "c1",
  humanId: "DE-1",
  branch: "card/de-1-retry",
  base: "main",
  path: ".code/worktrees/card-de-1",
  ahead: 1,
  behind: 0,
  additions: 4,
  deletions: 1,
  files: [
    { path: "retry.java", area: "unstaged", additions: 4, deletions: 1 },
    { path: "notes.md", area: "staged", additions: 1, deletions: 0 },
  ],
  commits: [{ sha: "abcdef123", subject: "notes", author: "a" }],
  pullRequest: null,
};

function show() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <CardGitPanel
        projectId="p1"
        cardId="c1"
        cardTitle="Retry"
        status={status}
        selectedPath={null}
        onSelectPath={vi.fn()}
      />
    </QueryClientProvider>,
  );
}

describe("CardGitPanel", () => {
  it("stages every unstaged file and commits with the typed message", async () => {
    show();
    expect(screen.getByTestId("card-git-panel")).toBeInTheDocument();
    fireEvent.click(screen.getByTestId("card-git-stage-all"));
    await waitFor(() => expect(stage).toHaveBeenCalledWith("p1", "c1", []));
    fireEvent.change(screen.getByTestId("card-git-commit-message"), {
      target: { value: "add retry" },
    });
    fireEvent.click(screen.getByTestId("card-git-commit"));
    await waitFor(() => expect(commit).toHaveBeenCalledWith("p1", "c1", "add retry"));
  });
});
