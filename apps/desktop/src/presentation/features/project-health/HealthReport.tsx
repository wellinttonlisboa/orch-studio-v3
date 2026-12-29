import { Check, ChevronDown } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import { waitingChecks } from "@/domain/doctor/healthFacts";
import { Spinner } from "@/presentation/components/ui/spinner";
import { HealthFacts } from "@/presentation/features/project-health/HealthFacts";
import { HealthPassedStrip } from "@/presentation/features/project-health/HealthPassedStrip";
import { HealthProblem } from "@/presentation/features/project-health/HealthProblem";
import { HealthSection } from "@/presentation/features/project-health/HealthSection";
import { HealthSummary } from "@/presentation/features/project-health/HealthSummary";
import type { HealthPlace } from "@/presentation/features/project-health/healthPlace";
import { useHealthHighlight } from "@/presentation/features/project-health/useHealthHighlight";
import { useHealthRepairs } from "@/presentation/features/project-health/useHealthRepairs";
import { useErrorText } from "@/presentation/hooks/useErrorText";
import { cn } from "@/presentation/lib/cn";

type HealthReportProps = {
  /** Null for this computer only. */
  place: HealthPlace | null;
  /** The person goes to another place of the app. */
  onLeave?: () => void;
  highlightProblems?: boolean;
  checkId?: string | null;
};

/** How a project is, what to solve, and what is fine. */
export function HealthReport({
  place,
  onLeave = () => undefined,
  highlightProblems = false,
  checkId = null,
}: HealthReportProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const { data: report, error } = useDoctorReport(place?.id ?? null);
  const repairs = useHealthRepairs(place?.id ?? null);
  const [open, setOpen] = useState(false);
  useHealthHighlight(Boolean(report), { highlightProblems, checkId });
  if (error && !report) {
    return <p className="text-sm text-destructive">{errorText(error)}</p>;
  }
  if (!report) {
    return (
      <p className="flex items-center gap-2 text-sm text-text-secondary">
        <Spinner className="size-4" />
        {t("health.checking")}
      </p>
    );
  }
  const problems = waitingChecks(report.checks);
  const facts = <HealthFacts checks={report.checks} place={place} />;
  const problem = (check: DoctorCheck) => (
    <HealthProblem
      key={check.id}
      check={check}
      place={place}
      repairs={repairs}
      onLeave={onLeave}
      highlighted={highlightProblems || check.id === checkId}
    />
  );
  const ofAgents = problems.filter((own) => own.category === "agents");
  const others = problems.filter((own) => own.category !== "agents");
  return (
    <div className="min-w-0 space-y-4">
      <HealthSummary report={report} problems={problems} repairs={repairs} />
      {others.length > 0 ? (
        <HealthSection title={t("health.toFix")} stacked>
          {others.map(problem)}
        </HealthSection>
      ) : null}
      {ofAgents.length > 0 ? (
        <HealthSection title={t("health.agents")} stacked>
          {ofAgents.map(problem)}
        </HealthSection>
      ) : null}
      {problems.length === 0 ? (
        facts
      ) : (
        <div className="overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
          <button
            type="button"
            aria-expanded={open}
            className="flex h-10 w-full items-center gap-2.5 px-3.5 text-left text-[13px] text-text-secondary hover:bg-surface-interactive/40"
            data-testid="health-passed"
            onClick={() => setOpen(!open)}
          >
            <Check className="size-[15px] text-status-emerald" aria-hidden />
            <span className="flex-1">{t("health.passed", { count: report.passCount })}</span>
            <ChevronDown
              className={cn("size-4 text-text-muted transition-transform", open && "rotate-180")}
              aria-hidden
            />
          </button>
          {open ? null : <HealthPassedStrip checks={report.checks} />}
        </div>
      )}
      {problems.length > 0 && open ? facts : null}
    </div>
  );
}
