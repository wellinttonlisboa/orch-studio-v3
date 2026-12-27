import errorsEn from "@locales/errors/en.json";
import errorsEs from "@locales/errors/es.json";
import errorsPtBR from "@locales/errors/pt-BR.json";
import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import en from "@/i18n/locales/en.json";
import es from "@/i18n/locales/es.json";
import ptBR from "@/i18n/locales/pt-BR.json";
import { readPersistedUiLocale } from "@/i18n/persistedUiLocale";
import { type SupportedLocale, supportedLocales } from "@/i18n/supportedLocales";

export { type SupportedLocale, supportedLocales };

/** The messages of the backend codes are shared with the command line, in `locales/errors`. */
function withErrors(texts: Record<string, string>, errors: Record<string, string>) {
  const named = Object.entries(errors).map(([code, text]) => [`errors.${code}`, text]);
  return { translation: { ...texts, ...Object.fromEntries(named) } };
}

const initialLocale = readPersistedUiLocale() ?? "en";

void i18n.use(initReactI18next).init({
  resources: {
    en: withErrors(en, errorsEn),
    "pt-BR": withErrors(ptBR, errorsPtBR),
    es: withErrors(es, errorsEs),
  },
  lng: initialLocale,
  fallbackLng: "en",
  interpolation: { escapeValue: false },
});

export default i18n;
