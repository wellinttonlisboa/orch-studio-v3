/** UI theme preference persisted in app settings. */
export type ThemePreference = "system" | "dark" | "light";

/** Supported UI locale codes. */
export type LanguagePreference = "en" | "pt-BR" | "es";

/** Machine-wide app settings. */
export interface AppSettings {
  theme: ThemePreference;
  language: LanguagePreference;
  developerName?: string;
  developerEmail?: string;
  developerHandle?: string;
}
