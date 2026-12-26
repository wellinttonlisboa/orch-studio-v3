import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { BoardColumn } from "@/presentation/components/ui/board-column";

describe("BoardColumn", () => {
  it("renders a column section with status styling", () => {
    render(
      <BoardColumn column="agent">
        <h3>Agent</h3>
      </BoardColumn>,
    );
    expect(screen.getByRole("heading", { name: "Agent" })).toBeInTheDocument();
    expect(screen.getByTestId("board-column-with_agent")).toBeInTheDocument();
    expect(screen.getByTestId("board-column-agent")).toBeInTheDocument();
    expect(document.querySelector("[data-slot='board-column']")).toBeTruthy();
  });
});
