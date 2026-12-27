/** What a project does in its own way. */
export interface ProjectOverrides {
  projectId: string;
  name: string;
  /** Names of the settings, as `git.remote` or `stage.implement`. */
  settings: string[];
  /** Commands of the repository that wait for a person of this computer. */
  commandsToConfirm: number;
}

/** Projects where a setting does not follow the general one. */
export function projectsThatChose(all: ProjectOverrides[], setting: string): ProjectOverrides[] {
  return all.filter((own) => own.settings.includes(setting));
}

/** How many settings a project chose among the ones whose names begin with any of these. */
export function countChoices(own: ProjectOverrides | undefined, prefixes: readonly string[]) {
  const settings = own?.settings ?? [];
  return settings.filter((name) => prefixes.some((prefix) => name.startsWith(prefix))).length;
}
