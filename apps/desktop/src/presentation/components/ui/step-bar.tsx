import type { CardPhase } from "@/domain/board/cardPhase";
import { CARD_PHASE_ORDER } from "@/domain/board/cardPhase";
import { cn } from "@/presentation/lib/cn";

type StepBarProps = {
  currentPhase: CardPhase;
  activePhases: CardPhase[];
  phaseLabel: (phase: CardPhase) => string;
  className?: string;
};

/** Compact ten-phase progress indicator for board cards. */
function StepBar({ currentPhase, activePhases, phaseLabel, className }: StepBarProps) {
  return (
    <ol
      data-slot="step-bar"
      className={cn("flex flex-wrap gap-0.5", className)}
      aria-label={phaseLabel(currentPhase)}
    >
      {CARD_PHASE_ORDER.map((phase) => {
        const active = activePhases.includes(phase);
        const isCurrent = phase === currentPhase;
        return (
          <li key={phase} className="list-none">
            <span
              title={phaseLabel(phase)}
              className={cn(
                "inline-block size-2 rounded-full border transition-colors",
                active
                  ? isCurrent
                    ? "border-primary bg-primary"
                    : "border-primary/50 bg-primary/30"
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
