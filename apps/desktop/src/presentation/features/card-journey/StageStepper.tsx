import { Check } from "lucide-react";
import { Fragment } from "react";
import { useTranslation } from "react-i18next";
import {
  CARD_WORK_STAGES,
  type CardStage,
  type CardStageView,
  type CardWorkStage,
} from "@/domain/board/cardStage";
import { cn } from "@/presentation/lib/cn";

type StageStepperProps = {
  stages: CardStageView[];
  currentStage: CardStage;
  running: boolean;
  onStageClick: (stage: CardWorkStage) => void;
};

/** The way of the card, from the refinement to the release. */
export function StageStepper({ stages, currentStage, running, onStageClick }: StageStepperProps) {
  const { t } = useTranslation();
  const progressByStage = new Map(stages.map((entry) => [entry.stage, entry.progress]));

  return (
    <nav
      className="flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto p-0.5"
      aria-label={t("cardJourney.stepper.label")}
      data-testid="card-journey-stepper"
    >
      {CARD_WORK_STAGES.map((stage, index) => {
        const progress = progressByStage.get(stage) ?? "pending";
        const current = stage === currentStage;
        const done = progress === "completed" && !current;
        const blocked = progress === "blocked";
        return (
          <Fragment key={stage}>
            {index > 0 ? (
              <span
                aria-hidden
                className={cn(
                  "h-px max-w-6 min-w-2 flex-1 bg-border-subtle",
                  (done || current) && "bg-status-emerald/60",
                )}
              />
            ) : null}
            <button
              type="button"
              aria-current={current ? "step" : undefined}
              className={cn(
                "flex shrink-0 items-center gap-1.5 rounded-full border border-transparent py-1 pr-2.5 pl-1 text-[12.5px] font-medium text-text-muted hover:text-text-primary",
                done && "text-text-secondary",
                current &&
                  "border-border-subtle bg-surface-interactive font-semibold text-text-primary",
              )}
              data-testid={`journey-stage-${stage}`}
              onClick={() => onStageClick(stage)}
            >
              <span
                className={cn(
                  "grid size-5 place-items-center rounded-full border border-border-subtle text-[11px]",
                  done && "border-status-emerald/40 bg-status-emerald/14 text-status-emerald",
                  current && (running ? "border-status-blue" : "border-status-emerald"),
                  blocked && "border-status-rose text-status-rose",
                )}
              >
                {done ? <Check className="size-3" aria-hidden /> : null}
                {current ? (
                  <span
                    className={cn(
                      "size-2 rounded-full",
                      running ? "bg-status-blue" : "bg-status-emerald",
                      blocked && "bg-status-rose",
                    )}
                  />
                ) : null}
                {done || current ? null : index + 1}
              </span>
              {t(`cardStage.${stage}`)}
            </button>
          </Fragment>
        );
      })}
    </nav>
  );
}
