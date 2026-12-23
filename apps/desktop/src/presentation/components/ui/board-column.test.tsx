import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { BoardColumn } from "@/presentation/components/ui/board-column";

describe("BoardColumn", () => {
  it("renders a column section with status styling", () => {
    render(
      <BoardColumn status="done">
        <h3>Done</h3>
      </BoardColumn>,
    );
    expect(screen.getByRole("heading", { name: "Done" })).toBeInTheDocument();
    expect(document.querySelector("[data-slot='board-column']")).toBeTruthy();
  });
});
