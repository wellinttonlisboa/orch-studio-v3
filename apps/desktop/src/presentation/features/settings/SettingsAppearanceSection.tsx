import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import type { AppSettings } from "@/domain/settings/appSettings";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

export function SettingsAppearanceSection() {
  const { t } = useTranslation();
  const { settings } = useGateways();
  const queryClient = useQueryClient();
  const setThemePreference = useUiStore((s) => s.setThemePreference);
  const setLocale = useUiStore((s) => s.setLocale);

  const appQuery = useQuery({
    queryKey: ["settings", "app", settings.kind],
    queryFn: () => settings.getAppSettings(),
  });

  const [draft, setDraft] = useState<AppSettings | null>(null);

  useEffect(() => {
    if (appQuery.data) {
      setDraft(appQuery.data);
    }
  }, [appQuery.data]);

  const saveApp = useMutation({
    mutationFn: (next: AppSettings) => settings.updateAppSettings(next),
    onSuccess: (saved) => {
      setDraft(saved);
      setThemePreference(saved.theme);
      setLocale(saved.language);
      const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
      document.documentElement.classList.toggle(
        "dark",
        resolveTheme(saved.theme, prefersDark) === "dark",
      );
      void queryClient.invalidateQueries({ queryKey: ["settings"] });
    },
  });

  if (!draft) {
    return <p className="text-sm text-text-secondary">{t("settings.loading")}</p>;
  }

  return (
    <div className="space-y-6" data-testid="settings-appearance">
      <SectionBlock title={t("settings.appearance.title")}>
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label={t("settings.appearance.theme")}>
            <Select
              value={draft.theme}
              onValueChange={(theme) =>
                setDraft({ ...draft, theme: theme as AppSettings["theme"] })
              }
            >
              <SelectTrigger aria-label={t("settings.appearance.theme")}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {(["system", "dark", "light"] as const).map((mode) => (
                  <SelectItem key={mode} value={mode}>
                    {t(`settings.appearance.theme.${mode}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Field>
          <Field label={t("settings.appearance.language")}>
            <Select
              value={draft.language}
              onValueChange={(language) =>
                setDraft({ ...draft, language: language as AppSettings["language"] })
              }
            >
              <SelectTrigger aria-label={t("settings.appearance.language")}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {(["en", "pt-BR", "es"] as const).map((code) => (
                  <SelectItem key={code} value={code}>
                    {t(`settings.appearance.language.${code}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Field>
        </div>
      </SectionBlock>

      <SectionBlock title={t("settings.profile.title")}>
        <Field label={t("settings.profile.name")}>
          <Input
            value={draft.developerName ?? ""}
            onChange={(e) => setDraft({ ...draft, developerName: e.target.value || undefined })}
            placeholder={t("settings.profile.name.placeholder")}
          />
        </Field>
        <Field label={t("settings.profile.email")}>
          <Input
            value={draft.developerEmail ?? ""}
            onChange={(e) => setDraft({ ...draft, developerEmail: e.target.value || undefined })}
            placeholder={t("settings.profile.email.placeholder")}
          />
        </Field>
        <Field label={t("settings.profile.handle")}>
          <Input
            value={draft.developerHandle ?? ""}
            onChange={(e) => setDraft({ ...draft, developerHandle: e.target.value || undefined })}
            placeholder={t("settings.profile.handle.placeholder")}
          />
        </Field>
      </SectionBlock>

      <Button
        onClick={() => saveApp.mutate(draft)}
        disabled={saveApp.isPending}
        animatedIcon="check"
        data-testid="settings-appearance-save"
      >
        {t("settings.save")}
      </Button>
    </div>
  );
}

function SectionBlock({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
      <h2 className="text-sm font-medium text-text-primary">{title}</h2>
      {children}
    </div>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="space-y-2">
      <Label>{label}</Label>
      {children}
    </div>
  );
}
