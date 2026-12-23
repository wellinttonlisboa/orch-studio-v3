import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { Checkbox } from "@/presentation/components/ui/checkbox";

describe("Checkbox", () => {
  it("renders as an accessible checkbox control", () => {
    render(<Checkbox aria-label="Stage file" />);
    expect(screen.getByRole("checkbox", { name: "Stage file" })).toBeInTheDocument();
  });

  it("forwards checked changes", () => {
    const onCheckedChange = vi.fn();
    render(<Checkbox aria-label="Toggle" onCheckedChange={onCheckedChange} />);
    fireEvent.click(screen.getByRole("checkbox", { name: "Toggle" }));
    expect(onCheckedChange).toHaveBeenCalled();
  });
});
