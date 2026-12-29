import { useTranslation } from "react-i18next";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { CheckAgainButton } from "@/presentation/features/project-health/CheckAgainButton";
import { HealthReport } from "@/presentation/features/project-health/HealthReport";
import type { HealthPlace } from "@/presentation/features/project-health/healthPlace";
import { useFormats } from "@/presentation/hooks/useFormats";

type ProjectHealthDialogProps = { project: Project; place: HealthPlace; onClose: () => void };

/** The health of a project, over the page of the projects. */
export function ProjectHealthDialog({ project, place, onClose }: ProjectHealthDialogProps) {
  const { t } = useTranslation();
  const { ago } = useFormats();
  const { data: report } = useDoctorReport(place.id);
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())}>
      <DialogContent
        className="max-h-[min(86vh,760px)] overflow-y-auto rounded-2xl p-5 sm:max-w-[520px]"
        data-testid="project-health"
      >
        <DialogHeader className="pr-16">
          <DialogTitle className="text-base">{t("health.title")}</DialogTitle>
          <DialogDescription className="flex min-w-0 items-center gap-2 text-[12.5px] text-text-muted">
            <ProjectTile icon={iconOf(project)} size="sm" />
            <span className="truncate font-semibold text-text-secondary">
              {project.displayName}
            </span>
            {report ? (
              <span className="shrink-0">
                {t("health.checked", { when: ago(report.checkedAtEpochMs) })}
              </span>
            ) : null}
          </DialogDescription>
        </DialogHeader>
        <CheckAgainButton projectId={place.id} className="absolute top-2.5 right-11" />
        <HealthReport place={place} onLeave={onClose} />
      </DialogContent>
    </Dialog>
  );
}
