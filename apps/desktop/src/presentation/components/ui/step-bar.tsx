import {
  CARD_JOURNEY_STEP_ORDER,
  type CardJourneyStep,
  type CardJourneyStepView,
} from "@/domain/board/cardJourneyStep";
import { cn } from "@/presentation/lib/cn";

type StepBarProps = {
  steps: CardJourneyStepView[];
  stepLabel: (step: CardJourneyStep) => string;
  className?: string;
  /** Highlights the current step when journey payload is sparse. */
  currentStep?: CardJourneyStep;
};

/** Compact nine-step progress indicator for board cards. */
function StepBar({ steps, stepLabel, className, currentStep }: StepBarProps) {
  const statusByStep = new Map(steps.map((entry) => [entry.step, entry.status]));
  const activeStep = currentStep ?? steps.find((entry) => entry.status === "active")?.step;

  return (
    <ol
      data-slot="step-bar"
      data-testid="journey-step-bar"
      className={cn("flex flex-wrap gap-0.5", className)}
      aria-label={activeStep ? stepLabel(activeStep) : undefined}
    >
      {CARD_JOURNEY_STEP_ORDER.map((step) => {
        const status = statusByStep.get(step) ?? "pending";
        const isCurrent = step === activeStep;
        return (
          <li key={step} className="list-none">
            <span
              title={stepLabel(step)}
              className={cn(
                "inline-block size-2 rounded-full border transition-colors",
                status === "completed"
                  ? "border-primary/50 bg-primary/30"
                  : status === "active" || isCurrent
                    ? "border-primary bg-primary"
                    : status === "blocked"
                      ? "border-destructive bg-destructive/60"
                      : "border-border bg-muted/40 opacity-40",
              )}
            />
          </li>
        );
      })}
    </ol>
  );
}

export { StepBar };
