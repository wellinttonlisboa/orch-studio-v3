import { CARD_WORK_STAGES, type CardStage, type CardStageView } from "@/domain/board/cardStage";
import { cn } from "@/presentation/lib/cn";

type StageBarProps = {
  stages: CardStageView[];
  currentStage: CardStage;
  stageLabel: (stage: CardStage) => string;
  className?: string;
};

/** Compact progress of a card through its stages. */
function StageBar({ stages, currentStage, stageLabel, className }: StageBarProps) {
  const progressByStage = new Map(stages.map((entry) => [entry.stage, entry.progress]));

  return (
    <ol
      data-slot="stage-bar"
      data-testid="card-stage-bar"
      className={cn("flex flex-wrap gap-0.5", className)}
      aria-label={stageLabel(currentStage)}
    >
      {CARD_WORK_STAGES.map((stage) => {
        const progress = progressByStage.get(stage) ?? "pending";
        return (
          <li key={stage} className="list-none">
            <span
              title={stageLabel(stage)}
              className={cn(
                "inline-block size-2 rounded-full border transition-colors",
                progress === "completed" && "border-primary/50 bg-primary/30",
                progress === "active" && "border-primary bg-primary",
                progress === "blocked" && "border-destructive bg-destructive/60",
                progress === "pending" && "border-border bg-muted/40 opacity-40",
              )}
            />
          </li>
        );
      })}
    </ol>
  );
}

export { StageBar };
