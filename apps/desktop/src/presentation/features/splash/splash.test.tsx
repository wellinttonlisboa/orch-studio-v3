import "@/i18n";
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { ReactElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  SPLASH_REVEAL_DELAY_MS,
  SPLASH_SLOW_AFTER_MS,
} from "@/application/bootstrap/bootstrapSteps";
import { formatBootstrapError } from "@/application/bootstrap/formatBootstrapError";
import {
  resolveBootstrapStepDwellMs,
  yieldForBootstrapStepProgress,
} from "@/application/bootstrap/runAppBootstrap";
import { SplashScreen } from "@/presentation/features/splash/SplashScreen";
import {
  RING_DESKTOP,
  RING_TOUCH,
  ringClearance,
  ringPercent,
} from "@/presentation/features/splash/splashRingMath";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";

function renderSplash(ui: ReactElement) {
  return render(<PresentationMotionProvider>{ui}</PresentationMotionProvider>);
}

describe("SplashScreen", () => {
  afterEach(() => cleanup());

  it("shows boot progress, dots, and version footer", () => {
    renderSplash(
      <SplashScreen
        mode="booting"
        stepIndex={2}
        version="3.0.0"
        reducedMotion
        replayKey={1}
        revealDelayMs={0}
      />,
    );
    expect(screen.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "75");
    expect(screen.getByText(/Loading projects/i)).toBeInTheDocument();
    expect(screen.getByText(/orch 3\.0\.0/i)).toBeInTheDocument();
    const dots = screen.getAllByTestId("splash-dot");
    expect(dots).toHaveLength(4);
    expect(dots[2]?.getAttribute("data-state")).toBe("active");
  });

  it("delays reveal until revealDelayMs elapses while booting", () => {
    vi.useFakeTimers();
    renderSplash(
      <SplashScreen
        mode="booting"
        stepIndex={0}
        version=""
        reducedMotion
        replayKey={1}
        revealDelayMs={300}
      />,
    );
    expect(screen.queryByRole("progressbar")).toBeNull();
    act(() => {
      vi.advanceTimersByTime(299);
    });
    expect(screen.queryByRole("progressbar")).toBeNull();
    act(() => {
      vi.advanceTimersByTime(1);
    });
    expect(screen.getByRole("progressbar")).toBeInTheDocument();
    vi.useRealTimers();
  });

  it("shows slow-boot message after slowAfterMs on the same step", () => {
    vi.useFakeTimers();
    renderSplash(
      <SplashScreen
        mode="booting"
        stepIndex={1}
        version=""
        reducedMotion
        replayKey={3}
        revealDelayMs={0}
        slowAfterMs={100}
      />,
    );
    expect(screen.getByText(/settings and profile/i)).toBeInTheDocument();
    act(() => {
      vi.advanceTimersByTime(100);
    });
    expect(screen.getByText(/Taking longer than usual/i)).toBeInTheDocument();
    vi.useRealTimers();
  });

  it("renders error mode with retry, details, and failed ring", () => {
    const onRetry = vi.fn();
    renderSplash(
      <SplashScreen
        mode="error"
        stepIndex={1}
        version=""
        reducedMotion
        replayKey={2}
        errorDetail="GET /api/health failed"
        onRetry={onRetry}
        revealDelayMs={0}
      />,
    );
    const fill = screen.getByTestId("splash-ring-fill");
    expect(fill).toHaveAttribute("data-failed", "true");
    expect(fill).toHaveAttribute("data-pct", "25");
    expect(screen.queryByRole("progressbar")).toBeNull();
    expect(screen.getByRole("alert")).toHaveTextContent(/Could not start Orch Studio/i);
    fireEvent.click(screen.getByRole("button", { name: /Try again/i }));
    expect(onRetry).toHaveBeenCalledOnce();
    fireEvent.click(screen.getByRole("button", { name: /Show details/i }));
    expect(screen.getByText(/GET \/api\/health failed/i)).toBeInTheDocument();
  });

  it("marks reduced motion on the splash root", () => {
    const { container } = renderSplash(
      <SplashScreen
        mode="booting"
        stepIndex={0}
        version=""
        reducedMotion
        replayKey={1}
        revealDelayMs={0}
      />,
    );
    expect(container.querySelector('[data-reduced-motion="true"]')).toBeTruthy();
  });

  it("fills the ring proportionally for each step", () => {
    const { rerender } = renderSplash(
      <SplashScreen
        mode="booting"
        stepIndex={0}
        version=""
        reducedMotion
        replayKey={1}
        revealDelayMs={0}
      />,
    );
    const expected = [25, 50, 75, 100];
    for (const [index, pct] of expected.entries()) {
      rerender(
        <PresentationMotionProvider>
          <SplashScreen
            mode="booting"
            stepIndex={index}
            version=""
            reducedMotion
            replayKey={1}
            revealDelayMs={0}
          />
        </PresentationMotionProvider>,
      );
      expect(screen.getByRole("progressbar")).toHaveAttribute("aria-valuenow", String(pct));
      expect(screen.getByTestId("splash-ring-fill")).toHaveAttribute("data-pct", String(pct));
    }
  });
});

describe("splash ring math", () => {
  it("counts only finished steps when failed", () => {
    expect(ringPercent(1, true)).toBe(25);
    expect(ringPercent(1, false)).toBe(50);
    expect(ringPercent(0, true)).toBe(0);
  });

  it("keeps ring clearance within expected bounds", () => {
    for (const size of [RING_DESKTOP, RING_TOUCH]) {
      expect(ringClearance(size)).toBeGreaterThanOrEqual(12);
      expect(ringClearance(size)).toBeLessThanOrEqual(16);
    }
  });
});

describe("bootstrap helpers", () => {
  it("formats errors for the detail panel", () => {
    expect(formatBootstrapError(new Error("Network"))).toBe("Network");
    expect(formatBootstrapError("offline")).toBe("offline");
  });

  it("skips dwell when pacing is disabled", async () => {
    vi.useFakeTimers();
    const started = Date.now();
    const promise = yieldForBootstrapStepProgress({ paceSteps: false });
    await act(async () => {
      await Promise.resolve();
      vi.runAllTimers();
      await promise;
    });
    expect(resolveBootstrapStepDwellMs({ paceSteps: false })).toBe(0);
    expect(
      resolveBootstrapStepDwellMs({
        bootStartedAt: started,
        revealDelayMs: SPLASH_REVEAL_DELAY_MS,
      }),
    ).toBe(0);
    vi.useRealTimers();
  });

  it("documents default slow and reveal timings", () => {
    expect(SPLASH_SLOW_AFTER_MS).toBe(8000);
    expect(SPLASH_REVEAL_DELAY_MS).toBe(250);
  });
});
