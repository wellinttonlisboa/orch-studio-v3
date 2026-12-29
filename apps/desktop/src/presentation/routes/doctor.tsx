import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { CheckAgainButton } from "@/presentation/features/project-health/CheckAgainButton";
import { HealthReport } from "@/presentation/features/project-health/HealthReport";
import { placeOf } from "@/presentation/features/project-health/healthPlace";

type DoctorSearch = {
  highlight?: "problems";
  check?: string;
};

export const Route = createFileRoute("/doctor")({
  validateSearch: (search: Record<string, unknown>): DoctorSearch => ({
    highlight: search.highlight === "problems" ? "problems" : undefined,
    check: typeof search.check === "string" ? search.check : undefined,
  }),
  component: DoctorPage,
});

/** The health of the project in use or, without one, of this computer. */
function DoctorPage() {
  const { t } = useTranslation();
  const { highlight, check } = Route.useSearch();
  const { activeProjectId } = useActiveProject();
  const entry = useProjectsHub().data?.find((own) => own.id === activeProjectId);
  const projectId = entry?.id ?? null;
  return (
    <section className="mx-auto w-full max-w-3xl space-y-5">
      <header className="flex items-start justify-between gap-3">
        <div className="min-w-0 space-y-1">
          <h2 className="text-lg font-semibold leading-tight tracking-tight">
            {t(entry ? "health.title" : "health.computerTitle")}
          </h2>
          {entry?.displayName ? (
            <p className="text-sm text-text-secondary">{entry.displayName}</p>
          ) : null}
        </div>
        <CheckAgainButton projectId={projectId} />
      </header>
      {activeProjectId && !entry ? null : (
        <HealthReport
          key={projectId}
          place={entry ? placeOf(entry) : null}
          highlightProblems={highlight === "problems"}
          checkId={check ?? null}
        />
      )}
    </section>
  );
}
