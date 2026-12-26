import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAttentionSettings } from "@/application/useCases/settings/useAttentionSettings";
import { useUpdateAttentionSettings } from "@/application/useCases/settings/useUpdateAttentionSettings";
import { type AttentionSettings, SHORTCUT_ACTION_IDS } from "@/domain/settings/attentionSettings";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { DEFAULT_SHORTCUT_CHORDS } from "@/presentation/lib/keyboardChord";

export function SettingsShortcutsSection() {
  const { t } = useTranslation();
  const query = useAttentionSettings();
  const save = useUpdateAttentionSettings();
  const [draft, setDraft] = useState<AttentionSettings | null>(null);

  useEffect(() => {
    if (query.data) {
      setDraft(query.data);
    }
  }, [query.data]);

  if (!draft) {
    return (
      <p className="text-sm text-text-secondary" data-testid="settings-shortcuts">
        {t("settings.loading")}
      </p>
    );
  }

  return (
    <div
      className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4"
      data-testid="settings-shortcuts"
    >
      <div className="space-y-1">
        <h2 className="text-sm font-medium text-text-primary">{t("settings.shortcuts.title")}</h2>
        <p className="text-sm text-text-secondary">{t("settings.shortcuts.subtitle")}</p>
      </div>
      <ul className="space-y-3">
        {SHORTCUT_ACTION_IDS.map((actionId) => {
          const value = draft.shortcutBindings[actionId] ?? "";
          return (
            <li key={actionId} className="grid gap-2 sm:grid-cols-2 sm:items-center">
              <Label htmlFor={`shortcut-${actionId}`}>
                {t(`settings.shortcuts.action.${actionId}`)}
              </Label>
              <Input
                id={`shortcut-${actionId}`}
                className="font-mono text-xs"
                placeholder={DEFAULT_SHORTCUT_CHORDS[actionId]}
                value={value}
                onChange={(event) =>
                  setDraft({
                    ...draft,
                    shortcutBindings: {
                      ...draft.shortcutBindings,
                      [actionId]: event.target.value,
                    },
                  })
                }
                data-testid={`settings-shortcut-${actionId}`}
              />
            </li>
          );
        })}
      </ul>
      <Button
        size="sm"
        disabled={save.isPending}
        data-testid="settings-shortcuts-save"
        onClick={() => save.mutate(draft)}
      >
        {t("settings.shortcuts.save")}
      </Button>
    </div>
  );
}
