import { CARD_WORK_STAGES } from "@/domain/board/cardStage";
import type { SettingsScope } from "@/presentation/features/settings/settingsLevel";

export type SettingsSectionId =
  | "project"
  | "newProjects"
  | "agents"
  | "memory"
  | "git"
  | "issues"
  | "codeHost"
  | "verifications"
  | "stageHooks"
  | "labels"
  | "notices"
  | "folders"
  | "appearance"
  | "usage"
  | "permissionsVault"
  | "clisModels"
  | "terminalShortcuts"
  | "devices"
  | "updatesSupport";

/** One setting, as the search finds it. */
export type SettingEntry = { id: string; titleKey: string };

export type SettingsSection = {
  id: SettingsSectionId;
  scopes: readonly SettingsScope[];
  /** Beginning of the names of its settings. */
  prefixes: readonly string[];
  entries: readonly SettingEntry[];
  /** The panel already says its own title. */
  titled?: boolean;
};

const BOTH = ["project", "general"] as const;

/** In the order of the screen. */
export const SETTINGS_SECTIONS: readonly SettingsSection[] = [
  {
    id: "project",
    scopes: ["project"],
    prefixes: [],
    entries: [
      { id: "project.icon", titleKey: "settings.project.icon" },
      { id: "project.name", titleKey: "settings.project.name" },
      { id: "project.pin", titleKey: "settings.project.pin" },
      { id: "project.actions", titleKey: "actions.title" },
      { id: "project.archive", titleKey: "projects.archive" },
      { id: "project.remove", titleKey: "projects.remove" },
    ],
  },
  {
    id: "newProjects",
    scopes: ["general"],
    prefixes: [],
    entries: [
      {
        id: "newProjects.prepare_after_clone",
        titleKey: "settings.newProjects.prepareAfterClone",
      },
      { id: "newProjects.create_repository", titleKey: "settings.newProjects.createRepository" },
    ],
  },
  {
    id: "agents",
    scopes: BOTH,
    prefixes: ["conversation.", "stage."],
    entries: [
      { id: "conversation.provider", titleKey: "settings.conversation.provider" },
      { id: "conversation.permission", titleKey: "settings.conversation.permission" },
      { id: "conversation.separate_copy", titleKey: "settings.conversation.separateCopy" },
      { id: "stage.default_provider", titleKey: "stageAgents.defaultCli" },
      ...CARD_WORK_STAGES.map((stage) => ({
        id: `stage.${stage}`,
        titleKey: `cardStage.${stage}`,
      })),
    ],
  },
  {
    id: "memory",
    scopes: BOTH,
    prefixes: ["memory."],
    entries: [
      { id: "memory.remember", titleKey: "settings.memory.remember" },
      { id: "memory.learn", titleKey: "settings.memory.learn" },
      { id: "memory.subjects", titleKey: "settings.memory.subjects" },
    ],
  },
  {
    id: "git",
    scopes: BOTH,
    prefixes: ["git."],
    entries: [
      { id: "git.base_branch", titleKey: "settings.git.baseBranch" },
      { id: "git.branch_naming", titleKey: "settings.git.branchNaming" },
      { id: "git.branch_prefix", titleKey: "settings.git.branchPrefix" },
      { id: "git.remote", titleKey: "settings.git.remote" },
    ],
  },
  {
    id: "issues",
    scopes: ["project"],
    prefixes: [],
    entries: [
      { id: "issues.address", titleKey: "settings.issues.address" },
      { id: "issues.project", titleKey: "settings.issues.project" },
      { id: "issues.key", titleKey: "settings.issues.key" },
    ],
  },
  {
    id: "codeHost",
    scopes: ["project"],
    prefixes: [],
    entries: [
      { id: "codeHost.cli", titleKey: "settings.codeHost.cli" },
      { id: "codeHost.key", titleKey: "settings.codeHost.key" },
    ],
  },
  { id: "verifications", scopes: ["project"], prefixes: [], entries: [] },
  { id: "stageHooks", scopes: BOTH, prefixes: [], entries: [] },
  { id: "labels", scopes: BOTH, prefixes: [], entries: [] },
  {
    id: "notices",
    scopes: BOTH,
    prefixes: ["notice."],
    entries: [
      { id: "notice.needs_you", titleKey: "settings.notices.needsYou" },
      { id: "notice.gate_failure", titleKey: "settings.notices.gateFailure" },
      { id: "notice.automation_failure", titleKey: "settings.notices.automationFailure" },
    ],
  },
  { id: "folders", scopes: ["project"], prefixes: [], entries: [] },
  { id: "appearance", scopes: ["general"], prefixes: [], entries: [] },
  { id: "usage", scopes: ["general"], prefixes: [], entries: [], titled: true },
  { id: "permissionsVault", scopes: ["general"], prefixes: [], entries: [], titled: true },
  { id: "clisModels", scopes: ["general"], prefixes: [], entries: [], titled: true },
  { id: "terminalShortcuts", scopes: ["general"], prefixes: [], entries: [] },
  { id: "devices", scopes: ["general"], prefixes: [], entries: [], titled: true },
  { id: "updatesSupport", scopes: ["general"], prefixes: [], entries: [] },
];

export function sectionsOf(scope: SettingsScope): SettingsSection[] {
  return SETTINGS_SECTIONS.filter((section) => section.scopes.includes(scope));
}

export type SettingsMatch = {
  scope: SettingsScope;
  section: SettingsSectionId;
  /** Null when the whole section matches. */
  entry: SettingEntry | null;
};

function plain(text: string): string {
  return text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();
}

/** Finds settings in every level that the person can reach, by their words in the language in use. */
export function findSettings(
  query: string,
  scopes: readonly SettingsScope[],
  text: (key: string) => string,
): SettingsMatch[] {
  const wanted = plain(query.trim());
  const has = (key: string) => plain(text(key)).includes(wanted);
  return SETTINGS_SECTIONS.flatMap((section) => {
    const found: (SettingEntry | null)[] = section.entries.filter((own) => has(own.titleKey));
    if (has(`settings.sections.${section.id}`) || has(`settings.words.${section.id}`)) {
      found.unshift(null);
    }
    const reachable = scopes.filter((scope) => section.scopes.includes(scope));
    return found.flatMap((entry) =>
      reachable.map((scope) => ({ scope, section: section.id, entry })),
    );
  });
}
