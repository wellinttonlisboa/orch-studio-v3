import { useTranslation } from "react-i18next";
import {
  useMemorySettings,
  useSaveMemorySettings,
} from "@/application/useCases/knowledge/useMemorySettings";
import { LEARN_MODES, type LearnMode } from "@/domain/knowledge/memorySettings";
import { Segmented } from "@/presentation/components/ui/segmented";
import { Switch } from "@/presentation/components/ui/switch";
import { LocalModelSetting } from "@/presentation/features/settings/LocalModelSetting";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import { SubjectReaderSetting } from "@/presentation/features/settings/SubjectReaderSetting";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useBackToGeneral } from "@/presentation/features/settings/useBackToGeneral";

/** Whether agents begin with what is known about the project. */
export function MemorySettings({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const settings = useMemorySettings(level.projectId).data;
  const save = useSaveMemorySettings(level.projectId);
  const backToGeneral = useBackToGeneral();
  const title = t("settings.memory.remember");
  const own = settings?.own.remember ?? null;
  const learnTitle = t("settings.memory.learn");
  const ownLearn = settings?.own.learn ?? null;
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
            () => save.mutateAsync({ remember: null }),
            () => save.mutate({ remember: own }),
          )
        }
      >
        <Switch
          aria-label={title}
          checked={settings?.remembers ?? false}
          disabled={!settings}
          data-testid="settings-memory-remember"
          onCheckedChange={(next) => save.mutate({ remember: next })}
        />
      </SettingRow>
      <SettingRow
        level={level}
        setting="memory.learn"
        title={learnTitle}
        text={t(`settings.memory.learnText.${settings?.learns ?? "ask"}`)}
        own={ownLearn !== null}
        onBack={() =>
          void backToGeneral(
            learnTitle,
            () => save.mutateAsync({ learn: null }),
            () => save.mutate({ learn: ownLearn }),
          )
        }
      >
        {settings ? (
          <Segmented<LearnMode>
            label={learnTitle}
            value={settings.learns}
            onChange={(learn) => save.mutate({ learn })}
            options={LEARN_MODES.map((value) => ({
              value,
              label: t(`settings.memory.learn.${value}`),
            }))}
            data-testid="settings-memory-learn"
          />
        ) : null}
      </SettingRow>
      <SubjectReaderSetting level={level} />
      <LocalModelSetting level={level} />
    </SettingGroup>
  );
}
