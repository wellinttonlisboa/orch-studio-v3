import { useIconHover } from "@animateicons/react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { AnimatedIcon } from "@/presentation/components/ui/animated-icon";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";

function HoverHarness({ name }: { name: "terminal" | "git-branch" }) {
  const { ref, triggerProps } = useIconHover();
  return (
    <button type="button" {...triggerProps}>
      <AnimatedIcon ref={ref} name={name} />
      Probe
    </button>
  );
}

describe("AnimatedIcon", () => {
  afterEach(() => {
    cleanup();
  });

  it("mounts inside hover trigger without error", () => {
    render(
      <PresentationMotionProvider>
        <HoverHarness name="terminal" />
      </PresentationMotionProvider>,
    );
    expect(screen.getByRole("button", { name: /Probe/ })).toBeInTheDocument();
  });

  it("supports git-branch icon name", () => {
    render(
      <PresentationMotionProvider>
        <HoverHarness name="git-branch" />
      </PresentationMotionProvider>,
    );
    expect(screen.getByRole("button")).toBeInTheDocument();
  });
});
