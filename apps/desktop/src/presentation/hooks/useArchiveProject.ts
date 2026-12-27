import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useChangeProject } from "@/application/useCases/projects/useChangeProject";
import type { Project } from "@/domain/project/project";

/** Puts a project away, and offers to bring it back at once. */
export function useArchiveProject() {
  const { t } = useTranslation();
  const change = useChangeProject();
  const put = (project: Project, archived: boolean) =>
    change.mutate(
      { id: project.id, change: { type: "archive", archived } },
      {
        onSuccess: () =>
          archived
            ? toast.success(t("projects.archived.done", { name: project.displayName }), {
                action: { label: t("common.undo"), onClick: () => put(project, false) },
              })
            : undefined,
      },
    );
  return { put, isPending: change.isPending };
}
