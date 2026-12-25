import { useTranslation } from "react-i18next";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import { useRerunProjectDoctor } from "@/application/useCases/doctor/useRerunProjectDoctor";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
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
  const report = useDoctorReport(projectId, { enabled: open && Boolean(projectId) });
  const rerun = useRerunProjectDoctor(projectId);

  const checks = rerun.data?.checks ?? report.data?.checks ?? [];

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[min(85vh,640px)] overflow-y-auto sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("projects.hub.doctorDialog.title")}</DialogTitle>
        </DialogHeader>
        {report.isLoading && !rerun.data ? <p className="text-sm">{t("state.loading")}</p> : null}
        {report.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
        {checks.length > 0 ? (
          <ul className="space-y-2">
            {checks.map((check) => (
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
                <div className="min-w-0 flex-1">
                  <p className="font-medium">{t(check.titleKey, { detail: check.detail ?? "" })}</p>
                  {check.detail ? (
                    <p className="text-xs text-text-muted tabular-nums">{check.detail}</p>
                  ) : null}
                  {check.subtitle ? (
                    <p className="text-xs text-text-secondary">{check.subtitle}</p>
                  ) : null}
                  {check.remediationKey ? (
                    <p className="text-xs text-text-muted">{t(check.remediationKey)}</p>
                  ) : null}
                </div>
              </li>
            ))}
          </ul>
        ) : null}
        <DialogFooter>
          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={!projectId || rerun.isPending}
            onClick={() => void rerun.mutateAsync()}
            data-testid="hub-doctor-rerun"
          >
            {rerun.isPending ? t("state.loading") : t("doctor.rerun")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
