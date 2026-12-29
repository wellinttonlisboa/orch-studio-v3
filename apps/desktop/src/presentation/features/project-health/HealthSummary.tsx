import { Check, Stethoscope, Wrench } from "lucide-react";
import { useTranslation } from "react-i18next";
import { isAutomatic } from "@/domain/doctor/checkRemedy";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import type { DoctorReport } from "@/domain/doctor/doctorReport";
import { Button } from "@/presentation/components/ui/button";
import { Spinner } from "@/presentation/components/ui/spinner";
import { healthTone } from "@/presentation/features/project-health/healthTone";
import type { HealthRepairs } from "@/presentation/features/project-health/useHealthRepairs";
import { useHealthWords } from "@/presentation/features/project-health/useHealthWords";
import { cn } from "@/presentation/lib/cn";

const LOOK = {
  fine: {
    box: "border-border-hairline bg-surface-elevated",
    mark: "bg-status-emerald/15 text-status-emerald",
  },
  warning: {
    box: "border-border-hairline bg-surface-elevated",
    mark: "bg-accent-muted text-accent-brand",
  },
  error: {
    box: "border-border-hairline bg-surface-elevated",
    mark: "bg-accent-muted text-accent-brand",
  },
  fixing: {
    box: "border-status-blue/25 bg-status-blue/8",
    mark: "bg-status-blue/15 text-status-blue",
  },
};

type HealthSummaryProps = {
  report: DoctorReport;
  problems: DoctorCheck[];
  repairs: HealthRepairs;
};

/** How the project is, in a line, and one button to solve what the app can. */
export function HealthSummary({ report, problems, repairs }: HealthSummaryProps) {
  const { t } = useTranslation();
  const words = useHealthWords();
  const fixable = problems.filter((own) => own.remedy && isAutomatic(own.remedy));
  const { running } = repairs;
  const look = LOOK[running ? "fixing" : healthTone(report)];
  const fine = !running && problems.length === 0;
  const text = () => {
    if (running) {
      return t("health.fixing.text");
    }
    if (problems.length === 0) {
      return t("health.fine.text", { count: report.passCount });
    }
    if (fixable.length === 0) {
      return t("health.byPerson");
    }
    return fixable.length === problems.length
      ? t("health.allFixable", { count: fixable.length })
      : t("health.fixable", { count: fixable.length });
  };
  return (
    <div
      className={cn("flex items-center gap-3 rounded-xl border p-3", look.box)}
      role="status"
      data-testid="health-summary"
    >
      <span
        className={cn("grid size-[34px] shrink-0 place-items-center rounded-[10px]", look.mark)}
      >
        {running ? (
          <Spinner className="size-[18px]" />
        ) : fine ? (
          <Check className="size-[18px]" aria-hidden />
        ) : (
          <Stethoscope className="size-[18px]" aria-hidden />
        )}
      </span>
      <div className="min-w-0 flex-1">
        <p className="text-sm font-semibold">
          {running
            ? t("health.fixing.title", {
                current: Math.min(running.done.length + 1, running.remedies.length),
                total: running.remedies.length,
              })
            : problems.length > 0
              ? t("health.problems", { count: problems.length })
              : words(report)}
        </p>
        <p className="text-[12.5px] text-text-secondary">{text()}</p>
      </div>
      {!running && fixable.length > 1 ? (
        <Button
          size="sm"
          data-testid="health-fix-all"
          onClick={() => repairs.run(fixable.flatMap((own) => own.remedy ?? []))}
        >
          <Wrench aria-hidden />
          {t("health.fixAll", { count: fixable.length })}
        </Button>
      ) : null}
    </div>
  );
}
