import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Progress } from "@/presentation/components/ui/progress";

describe("Progress", () => {
  it("exposes a progressbar with label", () => {
    render(<Progress value={40} aria-label="Completion" />);
    expect(screen.getByRole("progressbar", { name: "Completion" })).toBeInTheDocument();
  });
});
