export const SHORTCUT_ACTION_IDS = [
  "command_palette",
  "project_switcher",
  "new_card",
  "new_terminal",
] as const;

export type ShortcutActionId = (typeof SHORTCUT_ACTION_IDS)[number];

export type AttentionSettings = {
  notifyOnNeedsYou: boolean;
  notifyOnGateFailure: boolean;
  notifyOnAutomationFailure: boolean;
  mutedProjectIds: string[];
  shortcutBindings: Record<string, string>;
};

export type UpdateAttentionSettingsInput = AttentionSettings;
