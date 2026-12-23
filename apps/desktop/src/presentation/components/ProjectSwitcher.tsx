import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";

export function ProjectSwitcher() {
  const { t } = useTranslation();
  const { projectsQuery, activeProjectId, setActiveProjectId } = useActiveProject();

  if (projectsQuery.isLoading) {
    return <span className="text-xs text-[var(--color-text-secondary)]">{t("state.loading")}</span>;
  }

  const projects = projectsQuery.data ?? [];

  if (projects.length === 0) {
    return (
      <span className="text-xs text-[var(--color-text-secondary)]">{t("projects.noneActive")}</span>
    );
  }

  return (
    <label className="flex items-center gap-2 text-xs">
      <span className="text-[var(--color-text-secondary)]">{t("projects.activeLabel")}</span>
      <select
        className="max-w-[14rem] truncate rounded border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] px-2 py-1 text-xs text-[var(--color-text-primary)]"
        value={activeProjectId ?? ""}
        onChange={(event) => setActiveProjectId(event.target.value || null)}
        aria-label={t("projects.activeLabel")}
      >
        {projects.map((project) => (
          <option key={project.id} value={project.id}>
            {project.displayName}
          </option>
        ))}
      </select>
    </label>
  );
}
