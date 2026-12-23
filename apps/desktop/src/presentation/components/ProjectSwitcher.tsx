import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Label } from "@/presentation/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";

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
    <Label htmlFor="active-project-select" className="text-xs font-normal">
      <span className="text-[var(--color-text-secondary)]">{t("projects.activeLabel")}</span>
      <NativeSelect
        id="active-project-select"
        size="sm"
        className="max-w-[14rem] truncate"
        value={activeProjectId ?? ""}
        onChange={(event) => setActiveProjectId(event.target.value || null)}
        aria-label={t("projects.activeLabel")}
      >
        {projects.map((project) => (
          <NativeSelectOption key={project.id} value={project.id}>
            {project.displayName}
          </NativeSelectOption>
        ))}
      </NativeSelect>
    </Label>
  );
}
