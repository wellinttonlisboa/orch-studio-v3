import { render, screen } from "@testing-library/react";
import type { ReactElement } from "react";
import { describe, expect, it } from "vitest";
import { Button } from "@/presentation/components/ui/button";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";

function renderButton(ui: ReactElement) {
  return render(<PresentationMotionProvider>{ui}</PresentationMotionProvider>);
}

describe("Button", () => {
  it("renders label and default type=button", () => {
    renderButton(<Button>Save</Button>);
    const control = screen.getByRole("button", { name: "Save" });
    expect(control).toHaveAttribute("type", "button");
  });

  it("renders animated icon alongside children", () => {
    renderButton(<Button animatedIcon="plus">Add</Button>);
    expect(screen.getByRole("button", { name: "Add" })).toBeInTheDocument();
  });
});
