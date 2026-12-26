import { useTranslation } from "react-i18next";
import {
  CARD_WORK_STAGES,
  type CardStage,
  type CardStageView,
  type CardWorkStage,
} from "@/domain/board/cardStage";
import { Button } from "@/presentation/components/ui/button";
import { cn } from "@/presentation/lib/cn";

type StageStepperProps = {
  stages: CardStageView[];
  currentStage: CardStage;
  onStageClick: (stage: CardWorkStage) => void;
};

export function StageStepper({ stages, currentStage, onStageClick }: StageStepperProps) {
  const { t } = useTranslation();
  const progressByStage = new Map(stages.map((entry) => [entry.stage, entry.progress]));

  return (
    <nav
      className="flex flex-wrap gap-1"
      aria-label={t("cardJourney.stepper.label")}
      data-testid="card-journey-stepper"
    >
      {CARD_WORK_STAGES.map((stage, index) => {
        const progress = progressByStage.get(stage) ?? "pending";
        const isCurrent = stage === currentStage;
        return (
          <Button
            key={stage}
            type="button"
            size="sm"
            variant={isCurrent ? "default" : "outline"}
            className={cn(
              "h-8 flex-1 min-w-[4.5rem] px-2 text-[11px] font-medium",
              progress === "completed" && !isCurrent && "border-primary/40 bg-primary/5",
              progress === "blocked" && "border-destructive/50",
            )}
            data-testid={`journey-stage-${stage}`}
            onClick={() => onStageClick(stage)}
          >
            <span className="truncate">
              {index + 1}. {t(`cardStage.${stage}`)}
            </span>
          </Button>
        );
      })}
    </nav>
  );
}
