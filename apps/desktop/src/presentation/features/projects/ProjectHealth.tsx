import { Stethoscope } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { cn } from "@/presentation/lib/cn";

const TONE = {
  ok: "bg-status-emerald/12 text-status-emerald",
  warning: "bg-status-amber/12 text-status-amber",
  error: "bg-status-rose/12 text-status-rose",
  unknown: "bg-surface-interactive text-text-muted",
};

type ProjectHealthProps = { entry: ProjectHubEntry; onOpen: () => void };

/** Whether what the app checks in a project is fine. A click tells each check. */
export function ProjectHealth({ entry, onOpen }: ProjectHealthProps) {
  const { t } = useTranslation();
  const { failCount, warnCount } = entry.doctor;
  const level = !entry.layout.initialized
    ? "unknown"
    : failCount > 0
      ? "error"
      : warnCount > 0
        ? "warning"
        : "ok";
  const count = level === "error" ? failCount : level === "warning" ? warnCount : 0;
  const words = t(`projects.health.${level}`, { count });
  return (
    <button
      type="button"
      className={cn(
        "flex h-7 min-w-7 shrink-0 items-center justify-center gap-1 rounded-md text-xs font-bold tabular-nums transition-[filter] hover:brightness-125",
        count > 0 && "px-1.5",
        TONE[level],
      )}
      title={words}
      aria-label={t("projects.health.label", { state: words })}
      data-testid="hub-project-health"
      onClick={onOpen}
    >
      <Stethoscope className="size-[15px]" aria-hidden />
      {count > 0 ? count : null}
    </button>
  );
}
