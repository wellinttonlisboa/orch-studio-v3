import { ArrowRight, Bot, Check, Circle, LoaderCircle, Lock, UserRound, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { CardPipelineStep } from "@/domain/board/cardPipeline";
import { Button } from "@/presentation/components/ui/button";
import { pipelineDurationLabel } from "@/presentation/features/ide/pipelineDurationLabel";
import { useCliName } from "@/presentation/hooks/useCliName";
import { cn } from "@/presentation/lib/cn";

type CardPipelineStepRowProps = {
  step: CardPipelineStep;
  actorLabel: string | null;
  nextLabel: string | null;
  nextAction: string | null;
  onNext: () => void;
};

export function CardPipelineStepRow({
  step,
  actorLabel,
  nextLabel,
  nextAction,
  onNext,
}: CardPipelineStepRowProps) {
  const { t, i18n } = useTranslation();
  const cliName = useCliName();
  const actor =
    step.actor === "you"
      ? t("ide.pipeline.you")
      : (actorLabel ?? (step.actor ? cliName(step.actor) : null));
  const time =
    step.durationMs !== null
      ? pipelineDurationLabel(step.durationMs, i18n.language)
      : step.status === "upcoming"
        ? t("ide.pipeline.upcoming")
        : null;
  const gated = step.humanGate && step.status !== "done";
  const compact = !gated && (step.status === "done" || step.status === "upcoming");
  const locked = step.status === "blocked" || (gated && step.status !== "current");

  return (
    <div
      className={cn(
        "relative grid grid-cols-[17px_minmax(0,1fr)] gap-2 pb-2",
        "before:absolute before:top-[18px] before:bottom-0 before:left-2 before:border-l-[1.5px] before:border-border-subtle",
        step.status === "done" && "before:border-status-emerald/50",
        (step.status === "current" || step.status === "upcoming" || step.status === "blocked") &&
          "before:border-dashed",
        "last:before:hidden",
      )}
    >
      <span
        className={cn(
          "z-10 grid size-[17px] place-items-center rounded-full border border-border-subtle bg-surface-elevated text-text-muted",
          step.status === "done" &&
            "border-status-emerald bg-status-emerald text-accent-brand-foreground",
          step.status === "current" &&
            "border-accent-brand bg-accent-brand text-accent-brand-foreground shadow-[0_0_0_3px] shadow-accent-muted",
          step.status === "failed" && "border-status-rose bg-destructive-muted text-status-rose",
          locked && "rounded-[4px] border-status-amber bg-status-amber/10 text-status-amber",
        )}
      >
        {step.status === "done" ? <Check className="size-2.5" aria-hidden /> : null}
        {step.status === "current" ? <LoaderCircle className="size-2.5" aria-hidden /> : null}
        {step.status === "failed" ? <X className="size-2.5" aria-hidden /> : null}
        {locked ? <Lock className="size-2.5" aria-hidden /> : null}
        {step.status === "upcoming" && !locked ? <Circle className="size-1.5" aria-hidden /> : null}
      </span>
      <div>
        {compact ? (
          <div className="flex min-h-[18px] items-center gap-2">
            <span
              className={cn(
                "min-w-0 flex-1 text-[11.5px] font-semibold",
                step.status === "upcoming" && "font-medium text-text-muted",
              )}
            >
              {t(`ide.pipeline.step.${step.step}`)}
            </span>
            {actor ? (
              <span className="inline-flex items-center gap-1 text-[10px] text-text-muted">
                {step.actor === "you" ? <UserRound className="size-2.5" aria-hidden /> : null}
                {actor}
              </span>
            ) : null}
            <span className="min-w-[22px] text-right text-[10px] text-text-muted">{time}</span>
          </div>
        ) : (
          <>
            <div className="flex items-center justify-between gap-1">
              <span
                className={cn(
                  "text-[11.5px] font-semibold",
                  step.status === "current" && "font-bold text-accent-brand",
                )}
              >
                {t(`ide.pipeline.step.${step.step}`)}
              </span>
              {step.humanGate ? (
                <span className="inline-flex h-4 items-center gap-0.5 rounded border border-status-amber/40 bg-status-amber/10 px-1 text-[9px] font-semibold text-status-amber">
                  <UserRound className="size-2.5" aria-hidden />
                  {t("ide.pipeline.humanGate")}
                </span>
              ) : (
                <span className="text-[10px] text-text-muted">{time}</span>
              )}
            </div>
            <div className="mt-0.5 flex items-center justify-between text-[10px] text-text-muted">
              {step.humanGate ? (
                <span>
                  {t("ide.pipeline.you")}
                  {locked ? ` · ${t("ide.pipeline.blocked")}` : ""}
                </span>
              ) : (
                <span className="inline-flex items-center gap-1">
                  {actor ? (
                    step.actor === "you" ? (
                      <UserRound className="size-2.5" aria-hidden />
                    ) : (
                      <Bot className="size-2.5" aria-hidden />
                    )
                  ) : null}
                  {actor}
                </span>
              )}
              {step.status === "current" ? (
                <span className="text-accent-brand">{t("ide.pipeline.current")}</span>
              ) : null}
              {step.step === "homolog" ? <span>{t("ide.pipeline.homologSteps")}</span> : null}
              {step.step === "production" ? (
                <span>{t("ide.pipeline.productionApproval")}</span>
              ) : null}
            </div>
          </>
        )}
        {step.attempts.map((attempt) => (
          <p
            key={`${attempt.reason}-${attempt.durationMs}`}
            className="mt-1 flex items-center gap-1 rounded border border-status-rose/30 bg-destructive-muted px-1 py-0.5 text-[9.5px] text-status-rose"
          >
            <X className="size-2.5" aria-hidden />
            <span>
              {t(attempt.retried ? "ide.pipeline.failedRetried" : "ide.pipeline.failed", {
                reason: t(`ide.pipeline.reason.${attempt.reason}`, {
                  defaultValue: attempt.reason,
                }),
              })}
            </span>
            <span className="ml-auto">
              {pipelineDurationLabel(attempt.durationMs, i18n.language)}
            </span>
          </p>
        ))}
        {step.status === "current" && nextLabel ? (
          <div className="mt-1 rounded-[7px] border border-accent-brand/40 bg-accent-muted p-1.5">
            <p className="flex items-center gap-1 text-[10.5px] font-medium">
              <span className="inline-flex items-center gap-0.5 text-[9px] font-bold tracking-wide text-accent-brand uppercase">
                <ArrowRight className="size-2.5" aria-hidden />
                {t("ide.pipeline.next")}
              </span>
              {nextLabel}
            </p>
            <Button size="xs" className="mt-1.5 h-6 w-full text-[10.5px]" onClick={onNext}>
              {nextAction ?? t("ide.pipeline.openTask")}
              <ArrowRight className="size-2.5" aria-hidden />
            </Button>
          </div>
        ) : null}
      </div>
    </div>
  );
}
