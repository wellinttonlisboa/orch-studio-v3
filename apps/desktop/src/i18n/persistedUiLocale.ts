import { type SupportedLocale, supportedLocales } from "@/i18n/supportedLocales";

const UI_STORAGE_KEY = "orch-studio-ui";

/** Reads the language last persisted in the UI store, if any. */
export function readPersistedUiLocale(): SupportedLocale | undefined {
  if (typeof localStorage === "undefined") {
    return undefined;
  }
  try {
    const raw = localStorage.getItem(UI_STORAGE_KEY);
    if (!raw) {
      return undefined;
    }
    const parsed = JSON.parse(raw) as { state?: { locale?: string } };
    const locale = parsed.state?.locale;
    if (locale && (supportedLocales as readonly string[]).includes(locale)) {
      return locale as SupportedLocale;
    }
  } catch {
    return undefined;
  }
  return undefined;
}
