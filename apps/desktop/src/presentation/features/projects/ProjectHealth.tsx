import { Stethoscope } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { healthTone } from "@/presentation/features/project-health/healthTone";
import { useHealthWords } from "@/presentation/features/project-health/useHealthWords";
import { cn } from "@/presentation/lib/cn";

const TONE = {
  fine: "bg-status-emerald/12 text-status-emerald",
  warning: "bg-status-amber/12 text-status-amber",
  error: "bg-status-rose/12 text-status-rose",
};

type ProjectHealthProps = { entry: ProjectHubEntry; onOpen: () => void };

/** The worst that was found in a project, and how many things to solve. A click tells each one. */
export function ProjectHealth({ entry: { doctor }, onOpen }: ProjectHealthProps) {
  const { t } = useTranslation();
  const words = useHealthWords()(doctor);
  const count = doctor.failCount + doctor.warnCount;
  return (
    <button
      type="button"
      className={cn(
        "flex h-7 min-w-7 shrink-0 items-center justify-center gap-1 rounded-md text-xs font-bold tabular-nums transition-[filter] hover:brightness-125",
        count > 0 && "px-1.5",
        TONE[healthTone(doctor)],
      )}
      title={words}
      aria-label={t("health.label", { state: words })}
      data-testid="hub-project-health"
      onClick={onOpen}
    >
      <Stethoscope className="size-[15px]" aria-hidden />
      {count > 0 ? count : null}
    </button>
  );
}
