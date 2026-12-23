import { render, screen } from "@testing-library/react";
import type { ReactElement } from "react";
import { describe, expect, it } from "vitest";
import { BoardCard } from "@/presentation/components/ui/board-card";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";

function renderBoard(ui: ReactElement) {
  return render(<PresentationMotionProvider>{ui}</PresentationMotionProvider>);
}

describe("BoardCard", () => {
  it("renders children with board card semantics", () => {
    renderBoard(
      <BoardCard status="in_progress">
        <p>Implement slice</p>
      </BoardCard>,
    );
    expect(screen.getByText("Implement slice")).toBeInTheDocument();
    expect(document.querySelector("[data-slot='board-card']")).toBeTruthy();
  });
});
