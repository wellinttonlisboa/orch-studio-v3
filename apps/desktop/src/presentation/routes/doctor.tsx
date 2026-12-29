import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useProjectsHub } from "@/application/useCases/useProjectsHub";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { CheckAgainButton } from "@/presentation/features/project-health/CheckAgainButton";
import { HealthReport } from "@/presentation/features/project-health/HealthReport";
import { placeOf } from "@/presentation/features/project-health/healthPlace";

export const Route = createFileRoute("/doctor")({
  component: DoctorPage,
});

/** The health of the project in use or, without one, of this computer. */
function DoctorPage() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const entry = useProjectsHub().data?.find((own) => own.id === activeProjectId);
  const projectId = entry?.id ?? null;
  return (
    <section className="mx-auto max-w-3xl space-y-5">
      <PanelHeader
        title={t(entry ? "health.title" : "health.computerTitle")}
        description={entry?.displayName}
        actions={<CheckAgainButton projectId={projectId} />}
      />
      {activeProjectId && !entry ? null : (
        <HealthReport key={projectId} place={entry ? placeOf(entry) : null} />
      )}
    </section>
  );
}
