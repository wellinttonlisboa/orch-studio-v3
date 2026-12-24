import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import en from "@/i18n/locales/en.json";
import es from "@/i18n/locales/es.json";
import ptBR from "@/i18n/locales/pt-BR.json";
import { readPersistedUiLocale } from "@/i18n/persistedUiLocale";
import { type SupportedLocale, supportedLocales } from "@/i18n/supportedLocales";

export { type SupportedLocale, supportedLocales };

const initialLocale = readPersistedUiLocale() ?? "en";

void i18n.use(initReactI18next).init({
  resources: {
    en: { translation: en },
    "pt-BR": { translation: ptBR },
    es: { translation: es },
  },
  lng: initialLocale,
  fallbackLng: "en",
  interpolation: { escapeValue: false },
});

export default i18n;
