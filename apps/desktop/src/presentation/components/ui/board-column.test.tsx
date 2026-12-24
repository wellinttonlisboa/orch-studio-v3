import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { BoardColumn } from "@/presentation/components/ui/board-column";

describe("BoardColumn", () => {
  it("renders a column section with status styling", () => {
    render(
      <BoardColumn status="waiting">
        <h3>Waiting</h3>
      </BoardColumn>,
    );
    expect(screen.getByRole("heading", { name: "Waiting" })).toBeInTheDocument();
    expect(screen.getByTestId("board-column-waiting")).toBeInTheDocument();
    expect(document.querySelector("[data-slot='board-column']")).toBeTruthy();
  });
});
