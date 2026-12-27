import { Check, Circle } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { PlanStep } from "@/domain/agentRun/agentRun";
import { Pane } from "@/presentation/components/ui/pane";
import { Spinner } from "@/presentation/components/ui/spinner";
import { cn } from "@/presentation/lib/cn";

function StepIcon({ state }: { state: PlanStep["state"] }) {
  if (state === "in_progress") {
    return <Spinner />;
  }
  return state === "completed" ? (
    <Check className="size-3.5 text-status-emerald" aria-hidden />
  ) : (
    <Circle className="size-3.5 text-text-muted" aria-hidden />
  );
}

/** The agent's own list of what to do. */
export function RunPlanPane({ steps }: { steps: PlanStep[] }) {
  const { t } = useTranslation();
  if (steps.length === 0) {
    return null;
  }
  const done = steps.filter((step) => step.state === "completed").length;
  return (
    <Pane
      title={t("cardJourney.pane.plan")}
      aside={t("cardJourney.pane.doneOf", { done, total: steps.length })}
      data-testid="run-plan"
    >
      <ul className="space-y-2">
        {steps.map((step, place) => (
          <li
            // biome-ignore lint/suspicious/noArrayIndexKey: the list comes whole each time
            key={place}
            className={cn(
              "flex gap-2 text-[13px] leading-[19px] text-text-secondary",
              step.state === "in_progress" && "font-medium text-text-primary",
            )}
          >
            <span className="shrink-0 pt-[3px]">
              <StepIcon state={step.state} />
            </span>
            {step.text}
            <span className="sr-only">{t(`cardJourney.run.step.${step.state}`)}</span>
          </li>
        ))}
      </ul>
    </Pane>
  );
}
