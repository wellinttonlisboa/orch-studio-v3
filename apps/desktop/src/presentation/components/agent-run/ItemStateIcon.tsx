import { Ban, Check, Square, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AgentItemState } from "@/domain/agentRun/agentRun";
import { Spinner } from "@/presentation/components/ui/spinner";
import { cn } from "@/presentation/lib/cn";

const LOOK = {
  completed: { icon: Check, color: "text-status-emerald" },
  failed: { icon: X, color: "text-status-rose" },
  declined: { icon: Ban, color: "text-status-amber" },
  interrupted: { icon: Square, color: "text-text-muted" },
} as const;

/** How an action ended, or that it did not end yet. */
export function ItemStateIcon({ state }: { state: AgentItemState }) {
  const { t } = useTranslation();
  const label = <span className="sr-only">{t(`cardJourney.run.state.${state}`)}</span>;
  if (state === "in_progress") {
    return (
      <span className="shrink-0">
        <Spinner />
        {label}
      </span>
    );
  }
  const { icon: Icon, color } = LOOK[state];
  return (
    <span className="shrink-0">
      <Icon className={cn("size-3.5", color)} aria-hidden />
      {label}
    </span>
  );
}
