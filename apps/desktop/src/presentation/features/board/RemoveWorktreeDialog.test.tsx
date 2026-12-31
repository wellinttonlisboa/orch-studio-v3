import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { RemoveWorktreeDialog } from "@/presentation/features/board/RemoveWorktreeDialog";

const answer = vi.fn().mockResolvedValue(undefined);

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    worktree: {
      kind: "test",
      answerWorktreeRemoval: answer,
    },
  }),
}));

function show(dirty: boolean) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <RemoveWorktreeDialog
        projectId="p1"
        ask={{
          projectId: "p1",
          cardId: "card-1",
          humanId: "SP-1",
          branch: "card/sp-1-filter",
          path: ".code/worktrees/card-sp-1",
          dirty,
          reason: "merged",
        }}
        onClose={vi.fn()}
      />
    </QueryClientProvider>,
  );
}

describe("RemoveWorktreeDialog", () => {
  it("asks Keep or Remove for a clean worktree", () => {
    show(false);
    expect(screen.getByTestId("remove-worktree-dialog")).toHaveTextContent(
      "Remove worktree .code/worktrees/card-sp-1",
    );
    expect(screen.getByTestId("remove-worktree-keep")).toHaveTextContent("Keep");
    expect(screen.getByTestId("remove-worktree-remove")).toHaveTextContent("Remove");
  });

  it("needs a second destructive confirm when the worktree is dirty", async () => {
    show(true);
    fireEvent.click(screen.getByTestId("remove-worktree-remove"));
    expect(answer).not.toHaveBeenCalled();
    expect(screen.getByTestId("remove-worktree-remove")).toHaveTextContent("Remove");
    fireEvent.click(screen.getByTestId("remove-worktree-remove"));
    await waitFor(() => {
      expect(answer).toHaveBeenCalledWith("p1", "card-1", "remove", true);
    });
  });
});
