import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import "@/i18n";
import { SessionHealthDot } from "@/presentation/components/session/SessionHealthDot";

describe("SessionHealthDot", () => {
  it("renders a 6px health indicator with data-health", () => {
    render(<SessionHealthDot health="stalled" />);
    const dot = screen.getByTestId("session-health-dot");
    expect(dot).toHaveAttribute("data-health", "stalled");
    expect(dot.className).toMatch(/size-1\.5/);
  });
});
