import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useAppSettings } from "@/application/useCases/settings/useAppSettings";
import { useSaveAppSettings } from "@/application/useCases/settings/useSaveAppSettings";
import type { AppSettings } from "@/domain/settings/appSettings";
import { CommitInput } from "@/presentation/components/ui/commit-input";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingSelect } from "@/presentation/features/settings/SettingSelect";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

const THEMES = ["system", "dark", "light"] as const;
const LANGUAGES = ["en", "pt-BR", "es"] as const;
const PROFILE = [
  ["developerName", "name"],
  ["developerEmail", "email"],
  ["developerHandle", "handle"],
] as const;

export function SettingsAppearanceSection() {
  const { t } = useTranslation();
  const settings = useAppSettings().data;
  const save = useSaveAppSettings();
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const setLocale = useUiStore((s) => s.setLocale);

  if (!settings) {
    return <p className="text-sm text-text-secondary">{t("settings.loading")}</p>;
  }
  const change = (own: Partial<AppSettings>) =>
    save.mutate(own, {
      onSuccess: (saved) => {
        setThemePreference(saved.theme);
        setLocale(saved.language);
        const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
        document.documentElement.classList.toggle(
          "dark",
          resolveTheme(saved.theme, prefersDark) === "dark",
        );
      },
    });

  return (
    <div className="space-y-6" data-testid="settings-appearance">
      <SettingGroup title={t("settings.appearance.title")} place="computer">
        <Line title={t("settings.appearance.theme")}>
          <SettingSelect
            label={t("settings.appearance.theme")}
            value={settings.theme}
            options={THEMES.map((value) => ({
              value,
              label: t(`settings.appearance.theme.${value}`),
            }))}
            onChange={(theme) => change({ theme: theme as AppSettings["theme"] })}
          />
        </Line>
        <Line title={t("settings.appearance.language")}>
          <SettingSelect
            label={t("settings.appearance.language")}
            value={settings.language}
            options={LANGUAGES.map((value) => ({
              value,
              label: t(`settings.appearance.language.${value}`),
            }))}
            onChange={(language) => change({ language: language as AppSettings["language"] })}
            testId="settings-language"
          />
        </Line>
      </SettingGroup>
      <SettingGroup title={t("settings.profile.title")} place="computer">
        {PROFILE.map(([field, key]) => (
          <Line key={field} title={t(`settings.profile.${key}`)}>
            <CommitInput
              className="h-8 w-72"
              aria-label={t(`settings.profile.${key}`)}
              placeholder={t(`settings.profile.${key}.placeholder`)}
              value={settings[field] ?? ""}
              onCommit={(value) => change({ [field]: value || undefined })}
            />
          </Line>
        ))}
      </SettingGroup>
    </div>
  );
}

function Line({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-2.5">
      <span className="text-sm font-medium">{title}</span>
      {children}
    </div>
  );
}
