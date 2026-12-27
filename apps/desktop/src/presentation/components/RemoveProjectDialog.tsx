import { useTranslation } from "react-i18next";
import { useRemoveProject } from "@/application/useCases/useRemoveProject";
import type { Project } from "@/domain/project/project";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";

type RemoveProjectDialogProps = {
  /** Nothing while nobody asked. */
  project: Project | null;
  onClose: () => void;
};

/** Asks before the app forgets a project. */
export function RemoveProjectDialog({ project, onClose }: RemoveProjectDialogProps) {
  const { t } = useTranslation();
  const remove = useRemoveProject();
  return (
    <Dialog open={project !== null} onOpenChange={onClose}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {t("projects.removeTitle", { name: project?.displayName ?? "" })}
          </DialogTitle>
          <DialogDescription>{t("projects.removeText")}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button
            variant="destructive"
            disabled={remove.isPending}
            onClick={() => project && remove.mutate(project.id, { onSuccess: onClose })}
          >
            {t("projects.remove")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
