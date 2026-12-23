import { useTranslation } from "react-i18next";
import { type SupportedLocale, supportedLocales } from "@/i18n";
import { useUiStore } from "@/stores/uiStore";

export function LanguageSwitcher() {
  const { t } = useTranslation();
  const locale = useUiStore((s) => s.locale);
  const setLocale = useUiStore((s) => s.setLocale);

  return (
    <label className="flex items-center gap-1.5 text-xs text-[var(--color-text-secondary)]">
      <span className="sr-only">{t("language.label")}</span>
      <select
        className="rounded border border-[var(--color-border-subtle)] bg-[var(--color-surface-1)] px-2 py-1 text-xs text-[var(--color-text-primary)]"
        value={locale}
        onChange={(e) => setLocale(e.target.value as SupportedLocale)}
        aria-label={t("language.label")}
      >
        {supportedLocales.map((code) => (
          <option key={code} value={code}>
            {code}
          </option>
        ))}
      </select>
    </label>
  );
}
