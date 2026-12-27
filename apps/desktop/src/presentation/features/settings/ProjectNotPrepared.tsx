import { Folder } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useInitializeProject } from "@/application/useCases/projects/useInitializeProject";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";

/** The choices of the team are kept in the repository: without its folder there is no place. */
export function ProjectNotPrepared() {
  const { t } = useTranslation();
  const { activeProject } = useActiveProject();
  const prepare = useInitializeProject();
  if (!activeProject) {
    return null;
  }
  const { path, displayName } = activeProject;
  return (
    <Notice
      icon={Folder}
      tone="you"
      role="status"
      title={t("settings.notPrepared.title", { project: displayName })}
      actions={
        <Button
          type="button"
          size="sm"
          disabled={prepare.isPending}
          data-testid="settings-prepare-project"
          onClick={() => prepare.mutate({ path, displayName })}
        >
          {t("settings.notPrepared.action")}
        </Button>
      }
    >
      {t("settings.notPrepared.text")}
    </Notice>
  );
}
