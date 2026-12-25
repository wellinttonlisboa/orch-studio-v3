import { useTranslation } from "react-i18next";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { ProjectHubDoctorDot } from "@/presentation/features/projects/ProjectHubDoctorDot";

type ProjectHubDoctorDialogProps = {
  projectId: string | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

export function ProjectHubDoctorDialog({
  projectId,
  open,
  onOpenChange,
}: ProjectHubDoctorDialogProps) {
  const { t } = useTranslation();
  const report = useDoctorReport(projectId ?? undefined);

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[min(85vh,640px)] overflow-y-auto sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("projects.hub.doctorDialog.title")}</DialogTitle>
        </DialogHeader>
        {report.isLoading ? <p className="text-sm">{t("state.loading")}</p> : null}
        {report.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
        {report.data ? (
          <ul className="space-y-2">
            {report.data.checks.map((check) => (
              <li
                key={check.id}
                className="flex items-start gap-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
              >
                <ProjectHubDoctorDot
                  level={
                    check.severity === "fail"
                      ? "error"
                      : check.severity === "warn"
                        ? "warning"
                        : "ok"
                  }
                />
                <div className="min-w-0">
                  <p className="font-medium">{t(check.titleKey)}</p>
                  {check.remediationKey ? (
                    <p className="text-xs text-text-muted">{t(check.remediationKey)}</p>
                  ) : null}
                </div>
              </li>
            ))}
          </ul>
        ) : null}
      </DialogContent>
    </Dialog>
  );
}
