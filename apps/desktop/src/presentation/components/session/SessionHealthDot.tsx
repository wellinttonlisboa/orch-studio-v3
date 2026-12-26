import { useTranslation } from "react-i18next";
import type { SessionHealthState } from "@/domain/sessionDurable/sessionDurable";
import { cn } from "@/presentation/lib/cn";

const healthColor: Record<SessionHealthState, string> = {
  healthy: "bg-emerald-500",
  quiet: "bg-amber-400",
  stalled: "bg-red-500",
  stopping: "bg-sky-400",
};

type SessionHealthDotProps = {
  health: SessionHealthState | undefined;
  className?: string;
  title?: string;
};

export function SessionHealthDot({ health, className, title }: SessionHealthDotProps) {
  const { t } = useTranslation();
  const state = health ?? "healthy";
  const label = title ?? t(`sessions.health.${state}`);
  return (
    <span
      role="img"
      aria-label={label}
      title={label}
      className={cn("inline-block size-1.5 shrink-0 rounded-full", healthColor[state], className)}
      data-testid="session-health-dot"
      data-health={state}
    />
  );
}
