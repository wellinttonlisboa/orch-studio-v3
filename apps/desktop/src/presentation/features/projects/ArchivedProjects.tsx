import { useTranslation } from "react-i18next";
import { useArchivedProjects } from "@/application/useCases/useProjects";
import { iconOf } from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { useArchiveProject } from "@/presentation/hooks/useArchiveProject";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Projects that were put away. Everything of them is still there. */
export function ArchivedProjects() {
  const { t } = useTranslation();
  const { date } = useFormats();
  const projects = useArchivedProjects().data ?? [];
  const archive = useArchiveProject();
  return (
    <section
      className="max-w-3xl space-y-2"
      aria-label={t("projects.archived.title")}
      data-testid="archived-projects"
    >
      <p className="text-[13px] text-text-secondary">{t("projects.archived.text")}</p>
      {projects.length > 0 ? (
        <ul className="divide-y divide-border-hairline rounded-xl border border-border-hairline bg-surface-elevated">
          {projects.map((project) => (
            <li key={project.id} className="flex items-center gap-3 px-4 py-2.5">
              <ProjectTile icon={iconOf(project)} className="opacity-60" />
              <div className="min-w-0 flex-1">
                <p className="truncate text-sm font-semibold">{project.displayName}</p>
                <p className="text-[13px] text-text-secondary">
                  {t("projects.archived.since", { date: date(project.archivedAtUnixMs ?? 0) })}
                </p>
              </div>
              <Button
                size="sm"
                variant="outline"
                disabled={archive.isPending}
                onClick={() => archive.put(project, false)}
              >
                {t("projects.archived.restore")}
              </Button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="py-6 text-sm text-text-secondary">{t("projects.archived.none")}</p>
      )}
    </section>
  );
}
