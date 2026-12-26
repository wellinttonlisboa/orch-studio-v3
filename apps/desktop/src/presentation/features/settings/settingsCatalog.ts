export type SettingsGroupId =
  "delivery" | "agentsRuntime" | "securityGovernance" | "systemWorkspace";

export type SettingsSectionId =
  | "deliveryGeneral"
  | "deliveryLabels"
  | "attention"
  | "devicesNotifications"
  | "appearance"
  | "agentsDefaults"
  | "providersModels"
  | "stageHooks"
  | "projectGit"
  | "permissionsVault"
  | "usageQuotas"
  | "updates"
  | "shortcuts"
  | "observability";

export type SettingsSectionDef = {
  id: SettingsSectionId;
  group: SettingsGroupId;
  titleKey: string;
  keywords: string[];
};

export const SETTINGS_GROUPS: SettingsGroupId[] = [
  "delivery",
  "agentsRuntime",
  "securityGovernance",
  "systemWorkspace",
];

export const SETTINGS_SECTIONS: SettingsSectionDef[] = [
  {
    id: "deliveryGeneral",
    group: "delivery",
    titleKey: "settings.delivery.title",
    keywords: ["delivery", "quiet", "input", "session", "steer", "queue"],
  },
  {
    id: "deliveryLabels",
    group: "delivery",
    titleKey: "settings.delivery.labels.title",
    keywords: ["labels", "tags", "kanban", "swatch", "priority"],
  },
  {
    id: "attention",
    group: "delivery",
    titleKey: "settings.attentionPreferences.title",
    keywords: ["attention", "notify", "needs you", "gate", "automation", "muted"],
  },
  {
    id: "devicesNotifications",
    group: "delivery",
    titleKey: "settings.devicesNotifications.title",
    keywords: ["devices", "notifications", "pairing", "mobile", "index"],
  },
  {
    id: "appearance",
    group: "systemWorkspace",
    titleKey: "settings.appearance.title",
    keywords: ["theme", "language", "appearance", "profile", "developer"],
  },
  {
    id: "agentsDefaults",
    group: "agentsRuntime",
    titleKey: "settings.agents.global.title",
    keywords: ["agents", "cli", "defaults", "plan", "implement", "review"],
  },
  {
    id: "providersModels",
    group: "agentsRuntime",
    titleKey: "settings.providersModels.title",
    keywords: ["providers", "models", "catalog", "api"],
  },
  {
    id: "stageHooks",
    group: "agentsRuntime",
    titleKey: "settings.stageHooks.title",
    keywords: ["hooks", "stage", "command", "gate", "pre", "post"],
  },
  {
    id: "projectGit",
    group: "agentsRuntime",
    titleKey: "settings.projectGit.title",
    keywords: ["git", "worktree", "branch", "remote", "roots"],
  },
  {
    id: "permissionsVault",
    group: "securityGovernance",
    titleKey: "settings.permissionsVault.title",
    keywords: ["permissions", "vault", "secrets", "approval"],
  },
  {
    id: "usageQuotas",
    group: "securityGovernance",
    titleKey: "settings.usageQuotas.title",
    keywords: ["usage", "quota", "tokens", "budget"],
  },
  {
    id: "updates",
    group: "systemWorkspace",
    titleKey: "settings.updates.title",
    keywords: ["updates", "version", "desktop", "release"],
  },
  {
    id: "shortcuts",
    group: "systemWorkspace",
    titleKey: "settings.shortcuts.title",
    keywords: ["shortcuts", "keyboard", "command palette", "mod"],
  },
  {
    id: "observability",
    group: "systemWorkspace",
    titleKey: "settings.observability.title",
    keywords: ["observability", "support", "bundle", "doctor", "disk"],
  },
];

export function settingsSectionsForGroup(group: SettingsGroupId): SettingsSectionDef[] {
  return SETTINGS_SECTIONS.filter((section) => section.group === group);
}
