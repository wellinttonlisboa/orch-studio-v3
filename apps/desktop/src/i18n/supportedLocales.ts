/** Locales shipped with the desktop app. */
export const supportedLocales = ["en", "pt-BR", "es"] as const;

export type SupportedLocale = (typeof supportedLocales)[number];
