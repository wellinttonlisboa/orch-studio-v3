/** Ordered bootstrap steps shown on the splash screen during app startup. */
export type BootstrapStepKey = "health" | "settings" | "projects" | "agents";

export type BootstrapStepDefinition = {
  key: BootstrapStepKey;
  /** i18n key for the step status label (ellipsis added in the UI). */
  titleKey: string;
};

export const APP_BOOTSTRAP_STEPS: BootstrapStepDefinition[] = [
  { key: "health", titleKey: "splash.step.health" },
  { key: "settings", titleKey: "splash.step.settings" },
  { key: "projects", titleKey: "splash.step.projects" },
  { key: "agents", titleKey: "splash.step.agents" },
];

/** Splash stays hidden this long on browser boots so a fast path avoids a flash. */
export const SPLASH_REVEAL_DELAY_MS = 250;

/** One step running longer than this shows the slow-boot message. */
export const SPLASH_SLOW_AFTER_MS = 8000;

/** Minimum dwell after a step paints when pacing is enabled. */
export const SPLASH_STEP_DWELL_MS = 160;
