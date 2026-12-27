export const SHORTCUT_ACTION_IDS = [
  "command_palette",
  "project_switcher",
  "new_card",
  "new_terminal",
] as const;

export type ShortcutActionId = (typeof SHORTCUT_ACTION_IDS)[number];

/** Notices of a project; what is null follows the general ones. */
export type AttentionChoices = {
  needsYou: boolean | null;
  gateFailure: boolean | null;
  automationFailure: boolean | null;
};

export type NoticeKind = keyof AttentionChoices;

export const NO_ATTENTION_CHOICE: AttentionChoices = {
  needsYou: null,
  gateFailure: null,
  automationFailure: null,
};

export type AttentionSettings = {
  notifyOnNeedsYou: boolean;
  notifyOnGateFailure: boolean;
  notifyOnAutomationFailure: boolean;
  /** What each project chose, by its id. */
  projects: Record<string, AttentionChoices>;
  shortcutBindings: Record<string, string>;
};

export type UpdateAttentionSettingsInput = AttentionSettings;

/** The general answer for a kind of notice. */
export function generalNotice(settings: AttentionSettings, kind: NoticeKind): boolean {
  switch (kind) {
    case "gateFailure":
      return settings.notifyOnGateFailure;
    case "automationFailure":
      return settings.notifyOnAutomationFailure;
    default:
      return settings.notifyOnNeedsYou;
  }
}

/** Settings with another answer, of a project or, with null, of every project. */
export function withNotice(
  settings: AttentionSettings,
  projectId: string | null,
  kind: NoticeKind,
  value: boolean | null,
): AttentionSettings {
  if (projectId !== null) {
    const own = { ...(settings.projects[projectId] ?? NO_ATTENTION_CHOICE), [kind]: value };
    return { ...settings, projects: { ...settings.projects, [projectId]: own } };
  }
  const answer = value ?? generalNotice(settings, kind);
  switch (kind) {
    case "gateFailure":
      return { ...settings, notifyOnGateFailure: answer };
    case "automationFailure":
      return { ...settings, notifyOnAutomationFailure: answer };
    default:
      return { ...settings, notifyOnNeedsYou: answer };
  }
}
