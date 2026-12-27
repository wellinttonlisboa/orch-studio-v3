import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { Project } from "@/domain/project/project";
import { RemoveProjectDialog } from "@/presentation/components/RemoveProjectDialog";
import { Button } from "@/presentation/components/ui/button";
import { ProjectActionsGroup } from "@/presentation/features/settings/ProjectActionsGroup";
import { ProjectIdentityGroup } from "@/presentation/features/settings/ProjectIdentityGroup";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useArchiveProject } from "@/presentation/hooks/useArchiveProject";

/** What the project is in the app, and the ways out of it. */
export function ProjectSettings({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const { activeProject } = useActiveProject();
  const archive = useArchiveProject();
  const [leaving, setLeaving] = useState<Project | null>(null);
  if (!activeProject) {
    return null;
  }
  return (
    <>
      <ProjectIdentityGroup key={activeProject.id} level={level} project={activeProject} />
      <ProjectActionsGroup projectId={activeProject.id} />
      <SettingGroup title={t("settings.project.keep")} place="computer">
        <SettingRow
          level={level}
          setting="project.archive"
          title={t("projects.archive")}
          text={t("settings.project.archiveText")}
        >
          <Button
            size="sm"
            variant="outline"
            disabled={archive.isPending}
            onClick={() => archive.put(activeProject, true)}
          >
            {t("projects.archive")}
          </Button>
        </SettingRow>
        <SettingRow
          level={level}
          setting="project.remove"
          title={t("projects.remove")}
          text={t("settings.project.removeText")}
        >
          <Button
            size="sm"
            variant="ghost"
            className="text-destructive"
            onClick={() => setLeaving(activeProject)}
          >
            {t("projects.remove")}
          </Button>
        </SettingRow>
      </SettingGroup>
      <RemoveProjectDialog project={leaving} onClose={() => setLeaving(null)} />
    </>
  );
}
