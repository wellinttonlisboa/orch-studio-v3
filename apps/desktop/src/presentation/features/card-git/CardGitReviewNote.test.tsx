import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { CardGitReviewNote } from "@/presentation/features/card-git/CardGitReviewNote";

const add = vi.fn();

vi.mock("@/application/useCases/chatIde/useCardReviewNotes", () => ({
  useCardReviewNotes: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/chatIde/useAddCardReviewNote", () => ({
  useAddCardReviewNote: () => ({ mutate: add, isPending: false }),
}));

vi.mock("@/application/useCases/chatIde/useResolveCardReviewNote", () => ({
  useResolveCardReviewNote: () => ({ mutate: vi.fn(), isPending: false }),
}));

describe("CardGitReviewNote", () => {
  it("sends an inline note anchored to the line", () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      <QueryClientProvider client={client}>
        <CardGitReviewNote projectId="p1" cardId="c1" path="PixRetryPolicy.java" line={36} />
      </QueryClientProvider>,
    );
    expect(screen.getByText("Inline note · line 36")).toBeInTheDocument();
    fireEvent.change(screen.getByTestId("card-git-review-input"), {
      target: { value: "Add unit test for attempt = 0" },
    });
    fireEvent.click(screen.getByTestId("card-git-review-send"));
    expect(add).toHaveBeenCalledWith(
      expect.objectContaining({
        path: "PixRetryPolicy.java",
        line: 36,
        content: "Add unit test for attempt = 0",
      }),
    );
  });
});
