import { useTranslation } from "react-i18next";
import {
  useMemorySettings,
  useSaveMemorySettings,
} from "@/application/useCases/knowledge/useMemorySettings";
import { Switch } from "@/presentation/components/ui/switch";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useBackToGeneral } from "@/presentation/features/settings/useBackToGeneral";

/** Whether agents begin with what is known about the project. */
export function MemorySettings({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const settings = useMemorySettings(level.projectId).data;
  const save = useSaveMemorySettings(level.projectId);
  const backToGeneral = useBackToGeneral();
  const title = t("settings.memory.remember");
  const own = settings?.own ?? null;
  return (
    <SettingGroup title={t("settings.memory.title")} place="computer" data-testid="settings-memory">
      <SettingRow
        level={level}
        setting="memory.remember"
        title={title}
        text={t("settings.memory.rememberText")}
        own={own !== null}
        onBack={() =>
          void backToGeneral(
            title,
            () => save.mutateAsync(null),
            () => save.mutate(own),
          )
        }
      >
        <Switch
          aria-label={title}
          checked={settings?.remembers ?? false}
          disabled={!settings}
          data-testid="settings-memory-remember"
          onCheckedChange={(next) => save.mutate(next)}
        />
      </SettingRow>
    </SettingGroup>
  );
}
