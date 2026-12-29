import { Check, CircleX, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import { Spinner } from "@/presentation/components/ui/spinner";
import type { HealthPlace } from "@/presentation/features/project-health/healthPlace";
import { RemedyAction } from "@/presentation/features/project-health/RemedyAction";
import type { HealthRepairs } from "@/presentation/features/project-health/useHealthRepairs";
import { cn } from "@/presentation/lib/cn";

type HealthProblemProps = {
  check: DoctorCheck;
  place: HealthPlace | null;
  repairs: HealthRepairs;
  onLeave: () => void;
};

/** Something to solve: what it is, what the button does, and the button. */
export function HealthProblem({ check, place, repairs, onLeave }: HealthProblemProps) {
  const { t } = useTranslation();
  const { id, remedy, severity } = check;
  const { running } = repairs;
  const fixed = remedy !== undefined && Boolean(running?.done.includes(remedy));
  const next = running?.remedies.find((own) => !running.done.includes(own));
  const fixing = remedy !== undefined && remedy === next;
  const detail = check.id.startsWith("project_") ? place?.shortPath : check.detail;
  // The file has a line only when it is known.
  const help =
    id === "project_config" && check.detail
      ? t("health.check.project_config.helpAt", { line: check.detail })
      : t(`health.check.${id}.help`, { detail: detail ?? "" });
  return (
    <li className="flex items-center gap-3 px-3.5 py-3" data-testid={`health-problem-${id}`}>
      <span className="self-start pt-0.5" aria-hidden>
        {fixed ? (
          <Check className="size-[17px] text-status-emerald" />
        ) : fixing ? (
          <Spinner className="size-4 text-status-blue" />
        ) : severity === "fail" ? (
          <CircleX className="size-[17px] text-status-rose" />
        ) : (
          <TriangleAlert className="size-[17px] text-status-amber" />
        )}
      </span>
      <div className="min-w-0 flex-1">
        <p className={cn("text-[13.5px] font-semibold", fixed && "text-text-muted")}>
          {t(`health.check.${id}.problem`, { detail: check.detail ?? "" })}
        </p>
        <p className="pt-0.5 text-[12.5px] leading-[18px] break-words text-text-muted">{help}</p>
      </div>
      {fixed ? (
        <span className="text-[12.5px] font-semibold text-status-emerald">{t("health.fixed")}</span>
      ) : running || !remedy ? null : (
        <RemedyAction remedy={remedy} place={place} repairs={repairs} onLeave={onLeave} />
      )}
    </li>
  );
}
