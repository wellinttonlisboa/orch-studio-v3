import { useTranslation } from "react-i18next";
import {
  useNewProjectDefaults,
  useSaveNewProjectDefaults,
} from "@/application/useCases/settings/useNewProjectDefaults";
import type { NewProjectDefaults } from "@/domain/project/newProjectDefaults";
import { Switch } from "@/presentation/components/ui/switch";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";

const ROWS: { field: keyof NewProjectDefaults; setting: string }[] = [
  { field: "prepareAfterClone", setting: "newProjects.prepare_after_clone" },
  { field: "createRepository", setting: "newProjects.create_repository" },
];

/** What the app does by itself with a project that comes to this computer. */
export function NewProjectsSettings({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const defaults = useNewProjectDefaults().data;
  const save = useSaveNewProjectDefaults();
  return (
    <SettingGroup
      title={t("settings.newProjects.title")}
      place="computer"
      data-testid="settings-new-projects"
    >
      {ROWS.map(({ field, setting }) => {
        const title = t(`settings.newProjects.${field}`);
        return (
          <SettingRow
            key={field}
            level={level}
            setting={setting}
            title={title}
            text={t(`settings.newProjects.${field}Text`)}
          >
            <Switch
              aria-label={title}
              checked={defaults?.[field] ?? false}
              disabled={!defaults}
              onCheckedChange={(next) => save.mutate({ [field]: next })}
            />
          </SettingRow>
        );
      })}
    </SettingGroup>
  );
}
