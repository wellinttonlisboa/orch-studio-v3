import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useChangeProject } from "@/application/useCases/projects/useChangeProject";
import type { Project } from "@/domain/project/project";
import type { ProjectIcon } from "@/domain/project/projectIcon";
import { Input } from "@/presentation/components/ui/input";
import { Switch } from "@/presentation/components/ui/switch";
import { ProjectIconEditor } from "@/presentation/features/settings/ProjectIconEditor";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";

type ProjectIdentityGroupProps = { level: SettingsLevel; project: Project };

/** How the project shows in the app, on this computer. */
export function ProjectIdentityGroup({ level, project }: ProjectIdentityGroupProps) {
  const { t } = useTranslation();
  const change = useChangeProject();
  const { id, displayName, icon } = project;
  const [name, setName] = useState(displayName);
  useEffect(() => setName(displayName), [displayName]);
  const keepName = () => {
    const own = name.trim();
    if (own === "") {
      setName(displayName);
    } else if (own !== displayName) {
      change.mutate({ id, change: { type: "identity", displayName: own, icon } });
    }
  };
  const keepIcon = (next: ProjectIcon | null) =>
    change.mutate({ id, change: { type: "identity", displayName, icon: next } });
  const folder = project.path.split(/[\\/]/).filter(Boolean).at(-1) ?? project.path;
  return (
    <SettingGroup title={t("settings.project.identity")} place="computer">
      <ProjectIconEditor project={project} onChange={keepIcon} />
      <SettingRow
        level={level}
        setting="project.name"
        title={t("settings.project.name")}
        text={t("settings.project.nameText", { folder })}
      >
        <Input
          className="w-64"
          aria-label={t("settings.project.name")}
          value={name}
          onChange={(event) => setName(event.target.value)}
          onBlur={keepName}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              keepName();
            }
          }}
        />
      </SettingRow>
      <SettingRow
        level={level}
        setting="project.pin"
        title={t("settings.project.pin")}
        text={t("settings.project.pinText")}
      >
        <Switch
          aria-label={t("settings.project.pin")}
          checked={project.favorite}
          onCheckedChange={(pinned) => change.mutate({ id, change: { type: "pin", pinned } })}
        />
      </SettingRow>
    </SettingGroup>
  );
}
