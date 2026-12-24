import { ChevronDown, WifiOff } from "lucide-react";
import { motion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  APP_BOOTSTRAP_STEPS,
  SPLASH_REVEAL_DELAY_MS,
  SPLASH_SLOW_AFTER_MS,
} from "@/application/bootstrap/bootstrapSteps";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { SplashMark } from "@/presentation/features/splash/SplashMark";
import { SplashRing } from "@/presentation/features/splash/SplashRing";
import {
  RING_DESKTOP,
  RING_TOUCH,
  ringPercent,
} from "@/presentation/features/splash/splashRingMath";
import { usePrefersReducedMotion } from "@/presentation/hooks/usePrefersReducedMotion";
import { cn } from "@/presentation/lib/cn";

export type SplashScreenMode = "booting" | "error";

export type SplashScreenProps = {
  mode: SplashScreenMode;
  /** Active step while booting, or the step that failed. */
  stepIndex: number;
  version: string;
  reducedMotion: boolean;
  replayKey: number;
  errorDetail?: string;
  onRetry?: () => void;
  revealDelayMs?: number;
  slowAfterMs?: number;
};

function useTouchSplashLayout(): boolean {
  const [touch, setTouch] = useState(
    () => typeof window !== "undefined" && window.innerWidth < 1024,
  );
  useEffect(() => {
    const onResize = () => setTouch(window.innerWidth < 1024);
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);
  return touch;
}

export function SplashScreen({
  mode,
  stepIndex,
  version,
  reducedMotion,
  replayKey,
  errorDetail,
  onRetry,
  revealDelayMs = SPLASH_REVEAL_DELAY_MS,
  slowAfterMs = SPLASH_SLOW_AFTER_MS,
}: SplashScreenProps) {
  const { t } = useTranslation();
  const touch = useTouchSplashLayout();
  const sysReduced = usePrefersReducedMotion();
  const reduced = reducedMotion || sysReduced;
  const [detailsOpen, setDetailsOpen] = useState(false);
  const failed = mode === "error";
  const booting = mode === "booting";
  const stepCount = APP_BOOTSTRAP_STEPS.length;
  const step = Math.max(0, Math.min(stepIndex, stepCount - 1));
  const stepTitleKey = APP_BOOTSTRAP_STEPS[step]?.titleKey ?? "splash.step.health";
  const pct = ringPercent(stepIndex, failed);
  const ringSize = touch ? RING_TOUCH : RING_DESKTOP;

  const revealLatch = useRef(revealDelayMs <= 0);
  const [revealed, setRevealed] = useState(!booting || revealDelayMs <= 0);

  useEffect(() => {
    revealLatch.current = revealDelayMs <= 0;
    setRevealed(!booting || revealDelayMs <= 0);
  }, [booting, revealDelayMs]);

  useEffect(() => {
    if (!booting) {
      setRevealed(true);
      return;
    }
    if (revealLatch.current) {
      setRevealed(true);
      return;
    }
    if (revealDelayMs <= 0) {
      revealLatch.current = true;
      setRevealed(true);
      return;
    }
    setRevealed(false);
    const id = setTimeout(() => {
      revealLatch.current = true;
      setRevealed(true);
    }, revealDelayMs);
    return () => clearTimeout(id);
  }, [booting, revealDelayMs]);

  const [slow, setSlow] = useState(false);
  useEffect(() => {
    setSlow(false);
    if (!booting) {
      return;
    }
    const id = setTimeout(() => setSlow(true), slowAfterMs);
    return () => clearTimeout(id);
  }, [booting, stepIndex, slowAfterMs]);

  useEffect(() => {
    if (failed && revealed) {
      document.getElementById("splash-retry")?.focus();
    }
  }, [failed, revealed]);

  const stepLabel = t(stepTitleKey).replace(/…$/u, "");
  const statusLabel = slow ? t("splash.slow") : t("splash.step.inProgress", { step: stepLabel });
  const detailText = errorDetail ?? t("splash.error.genericDetail");
  const failedSummary = t("splash.error.failedAtStep", { step: stepLabel });

  const progressAria = booting
    ? {
        role: "progressbar" as const,
        "aria-label": t("splash.progress.label"),
        "aria-valuenow": pct,
        "aria-valuemin": 0,
        "aria-valuemax": 100,
        "aria-valuetext": t("splash.progress.aria", { done: step + 1, total: stepCount }),
      }
    : undefined;

  return (
    <div
      key={`splash-${replayKey}-${mode}`}
      className={cn(
        "dark fixed inset-0 z-50 flex min-h-dvh items-center justify-center overflow-hidden bg-surface-0 text-text-primary",
        "bg-[radial-gradient(42%_38%_at_50%_44%,color-mix(in_oklch,var(--primary)_18%,transparent),transparent_70%),radial-gradient(70%_60%_at_50%_120%,color-mix(in_oklch,var(--accent-brand)_10%,transparent),transparent)]",
      )}
      data-testid={touch ? "splash-mobile" : undefined}
      data-reduced-motion={reduced ? "true" : undefined}
      role="status"
      aria-live="polite"
      aria-busy={booting}
    >
      {revealed && (
        <>
          <motion.div
            className="flex w-[min(420px,88%)] flex-col items-center gap-[22px]"
            initial={reduced ? false : { opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            transition={reduced ? { duration: 0 } : { duration: 0.2 }}
          >
            <div className="flex flex-col items-center gap-[18px]">
              <SplashRing
                size={ringSize}
                pct={pct}
                failed={failed}
                glow={booting}
                reducedMotion={reduced}
                aria={progressAria}
              >
                <SplashMark size={ringSize.mark} animated={!reduced} key={replayKey} />
              </SplashRing>
              <p className="flex items-baseline gap-1 text-[1.65rem] font-semibold tracking-tight">
                <span className="text-primary">{t("splash.wordmark.orch")}</span>
                <span className="text-muted-foreground">{t("splash.wordmark.studio")}</span>
              </p>
            </div>

            {booting && (
              <div className="flex flex-col items-center gap-2.5">
                <p className="m-0 text-center text-sm text-text-secondary">{statusLabel}</p>
                <div className="flex items-center gap-1.5" aria-hidden="true">
                  {APP_BOOTSTRAP_STEPS.map((splashStep, index) => (
                    <span
                      key={splashStep.key}
                      data-testid="splash-dot"
                      className={cn(
                        "h-1.5 w-1.5 rounded-full bg-surface-2 transition-[width,background-color] duration-200",
                        index < stepIndex && "bg-primary",
                        index === stepIndex &&
                          "w-[18px] bg-gradient-to-r from-primary to-accent-brand",
                      )}
                      data-state={
                        index < stepIndex ? "done" : index === stepIndex ? "active" : "todo"
                      }
                    />
                  ))}
                </div>
              </div>
            )}

            {failed && (
              <Card className="w-full gap-0 border-destructive/30 bg-card/95 py-4" role="alert">
                <motion.div
                  className="px-4"
                  initial={reduced ? false : { opacity: 0, y: 6 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={reduced ? { duration: 0 } : { duration: 0.2 }}
                >
                  <div className="flex gap-3">
                    <span className="grid size-9 shrink-0 place-items-center rounded-[10px] border border-destructive/25 bg-destructive-muted text-destructive">
                      <WifiOff className="size-5" aria-hidden="true" />
                    </span>
                    <div className="min-w-0">
                      <motion.div className="font-semibold text-foreground">
                        {t("splash.error.title")}
                      </motion.div>
                      <div className="mt-0.5 text-[13px] text-muted-foreground">
                        {failedSummary}
                      </div>
                    </div>
                  </div>
                  <div className={cn("mt-3.5 flex flex-wrap gap-2", touch && "flex-col")}>
                    <Button
                      id="splash-retry"
                      type="button"
                      animatedIcon="refresh"
                      onClick={onRetry}
                      className={touch ? "w-full" : undefined}
                    >
                      {t("splash.error.retry")}
                    </Button>
                    <Button
                      type="button"
                      variant="outline"
                      onClick={() => setDetailsOpen((open) => !open)}
                      aria-expanded={detailsOpen}
                      aria-controls="splash-det"
                      className={cn(touch && "w-full")}
                    >
                      {detailsOpen ? t("splash.error.hideDetails") : t("splash.error.showDetails")}
                      <ChevronDown
                        className={cn("size-4 transition-transform", detailsOpen && "rotate-180")}
                        aria-hidden="true"
                      />
                    </Button>
                  </div>
                  {detailsOpen && (
                    <pre
                      id="splash-det"
                      className="mt-3 max-h-48 overflow-auto whitespace-pre-wrap rounded-[10px] border border-border bg-muted p-3 font-mono text-xs leading-relaxed text-muted-foreground"
                    >
                      {detailText}
                    </pre>
                  )}
                </motion.div>
              </Card>
            )}
          </motion.div>

          {version ? (
            <footer className="absolute inset-x-0 bottom-3.5 text-center font-mono text-xs text-text-muted">
              {t("splash.footer", { version })}
            </footer>
          ) : (
            <footer
              className="absolute inset-x-0 bottom-3.5 text-center font-mono text-xs text-transparent"
              aria-hidden
            >
              orch
            </footer>
          )}
        </>
      )}
    </div>
  );
}
