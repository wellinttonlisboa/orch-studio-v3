import { useTranslation } from "react-i18next";
import {
  CARD_JOURNEY_STEP_ORDER,
  type CardJourneyStep,
  type CardJourneyStepView,
} from "@/domain/board/cardJourneyStep";
import { Button } from "@/presentation/components/ui/button";
import { cn } from "@/presentation/lib/cn";

type JourneyStepperProps = {
  steps: CardJourneyStepView[];
  currentStep: CardJourneyStep;
  onStepClick: (step: CardJourneyStep) => void;
};

export function JourneyStepper({ steps, currentStep, onStepClick }: JourneyStepperProps) {
  const { t } = useTranslation();
  const statusByStep = new Map(steps.map((entry) => [entry.step, entry.status]));

  return (
    <nav
      className="flex flex-wrap gap-1"
      aria-label={t("cardJourney.stepper.label")}
      data-testid="card-journey-stepper"
    >
      {CARD_JOURNEY_STEP_ORDER.map((step, index) => {
        const status = statusByStep.get(step) ?? "pending";
        const isCurrent = step === currentStep;
        return (
          <Button
            key={step}
            type="button"
            size="sm"
            variant={isCurrent ? "default" : "outline"}
            className={cn(
              "h-8 flex-1 min-w-[4.5rem] px-2 text-[11px] font-medium",
              status === "completed" && !isCurrent && "border-primary/40 bg-primary/5",
              status === "blocked" && "border-destructive/50",
            )}
            data-testid={`journey-step-${step}`}
            onClick={() => onStepClick(step)}
          >
            <span className="truncate">
              {index + 1}. {t(`cardJourney.steps.${step}`)}
            </span>
          </Button>
        );
      })}
    </nav>
  );
}
