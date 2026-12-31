import { useTranslation } from "react-i18next";
import { useAttentionSettings } from "@/application/useCases/settings/useAttentionSettings";
import { useUpdateAttentionSettings } from "@/application/useCases/settings/useUpdateAttentionSettings";
import { IDE_SHORTCUTS } from "@/domain/ide/ideShortcut";
import { SHORTCUT_ACTION_IDS } from "@/domain/settings/attentionSettings";
import { CommitInput } from "@/presentation/components/ui/commit-input";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { DEFAULT_SHORTCUT_CHORDS, formatChordLabel } from "@/presentation/lib/keyboardChord";

export function SettingsShortcutsSection() {
  const { t } = useTranslation();
  const settings = useAttentionSettings().data;
  const save = useUpdateAttentionSettings();
  return (
    <SettingGroup
      title={t("settings.shortcuts.title")}
      place="computer"
      data-testid="settings-shortcuts"
    >
      {SHORTCUT_ACTION_IDS.map((actionId) => {
        const name = t(`settings.shortcuts.action.${actionId}`);
        return (
          <div
            key={actionId}
            className="flex flex-wrap items-center justify-between gap-3 px-4 py-2.5"
          >
            <span className="text-sm font-medium">{name}</span>
            <CommitInput
              className="h-8 w-56 font-mono text-[13px] md:text-[13px]"
              aria-label={name}
              placeholder={DEFAULT_SHORTCUT_CHORDS[actionId]}
              value={settings?.shortcutBindings[actionId] ?? ""}
              disabled={!settings}
              data-testid={`settings-shortcut-${actionId}`}
              onCommit={(chord) =>
                save.mutate((before) => ({
                  ...before,
                  shortcutBindings: { ...before.shortcutBindings, [actionId]: chord },
                }))
              }
            />
          </div>
        );
      })}
      {IDE_SHORTCUTS.map((shortcut) => (
        <div
          key={shortcut.id}
          className="flex flex-wrap items-center justify-between gap-3 px-4 py-2.5"
          data-testid={`settings-ide-shortcut-${shortcut.id}`}
        >
          <span className="text-sm font-medium">{t(`settings.shortcuts.ide.${shortcut.id}`)}</span>
          <kbd className="font-mono text-[13px] text-text-muted">
            {formatChordLabel(shortcut.chord)}
          </kbd>
        </div>
      ))}
    </SettingGroup>
  );
}
