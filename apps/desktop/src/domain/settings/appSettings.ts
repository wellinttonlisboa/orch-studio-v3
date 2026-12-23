/** UI theme preference persisted in app settings. */
export type ThemePreference = "system" | "dark" | "light";

/** Supported UI locale codes. */
export type LanguagePreference = "en" | "pt-BR" | "es";

/** Workflow stages for per-stage default agent selection. */
export type WorkflowStage = "plan" | "implement" | "review";

/** Machine-wide app settings. */
export interface AppSettings {
  theme: ThemePreference;
  language: LanguagePreference;
  developerName?: string;
  developerEmail?: string;
  developerHandle?: string;
  globalAgentKind?: string;
  stageAgentKinds: Partial<Record<WorkflowStage, string>>;
}

/** Per-project agent CLI defaults. */
export interface ProjectAgentDefaults {
  projectAgentKind?: string;
  stageAgentKinds: Partial<Record<WorkflowStage, string>>;
}
