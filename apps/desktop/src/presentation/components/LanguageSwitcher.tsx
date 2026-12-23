import { useTranslation } from "react-i18next";
import { type SupportedLocale, supportedLocales } from "@/i18n";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { useUiStore } from "@/stores/uiStore";

export function LanguageSwitcher() {
  const { t } = useTranslation();
  const locale = useUiStore((s) => s.locale);
  const setLocale = useUiStore((s) => s.setLocale);

  return (
    <label
      htmlFor="language-select"
      className="flex items-center gap-1.5 text-xs text-[var(--color-text-secondary)]"
    >
      <span className="sr-only">{t("language.label")}</span>
      <NativeSelect
        id="language-select"
        size="sm"
        className="max-w-[5.5rem]"
        value={locale}
        onChange={(e) => setLocale(e.target.value as SupportedLocale)}
        aria-label={t("language.label")}
      >
        {supportedLocales.map((code) => (
          <NativeSelectOption key={code} value={code}>
            {code}
          </NativeSelectOption>
        ))}
      </NativeSelect>
    </label>
  );
}
