import type {
  AttentionSettings,
  UpdateAttentionSettingsInput,
} from "@/domain/settings/attentionSettings";
import type {
  AttentionShortcutSettingsDto,
  UpdateAttentionShortcutSettingsBody,
} from "@/infrastructure/generated/bindings";

export function mapAttentionSettings(dto: AttentionShortcutSettingsDto): AttentionSettings {
  return {
    notifyOnNeedsYou: dto.notify_on_needs_you,
    notifyOnGateFailure: dto.notify_on_gate_failure,
    notifyOnAutomationFailure: dto.notify_on_automation_failure,
    mutedProjectIds: [...dto.muted_project_ids],
    shortcutBindings: { ...dto.shortcut_bindings },
  };
}

export function toUpdateAttentionSettingsBody(
  input: UpdateAttentionSettingsInput,
): UpdateAttentionShortcutSettingsBody {
  return {
    notify_on_needs_you: input.notifyOnNeedsYou,
    notify_on_gate_failure: input.notifyOnGateFailure,
    notify_on_automation_failure: input.notifyOnAutomationFailure,
    muted_project_ids: [...input.mutedProjectIds],
    shortcut_bindings: { ...input.shortcutBindings },
  };
}
