/** Where the choices of the screen apply. */
export type SettingsScope = "project" | "general";

/** The level in sight. */
export type SettingsLevel = {
  /** Null for the general one. */
  projectId: string | null;
  projectName: string;
  /** Whether the project has where to keep the choices of the team. The general level always has. */
  prepared: boolean;
};
