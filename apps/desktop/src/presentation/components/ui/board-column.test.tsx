import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { BoardColumn } from "@/presentation/components/ui/board-column";

describe("BoardColumn", () => {
  it("renders a column section with status styling", () => {
    render(
      <BoardColumn column="working">
        <h3>Working</h3>
      </BoardColumn>,
    );
    expect(screen.getByRole("heading", { name: "Working" })).toBeInTheDocument();
    expect(screen.getByTestId("board-column-working")).toBeInTheDocument();
    expect(document.querySelector("[data-slot='board-column']")).toBeTruthy();
  });
});
