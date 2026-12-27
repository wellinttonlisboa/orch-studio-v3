import type {
  AttentionChoices,
  AttentionSettings,
  UpdateAttentionSettingsInput,
} from "@/domain/settings/attentionSettings";
import type {
  AttentionChoicesDto,
  AttentionShortcutSettingsDto,
  UpdateAttentionShortcutSettingsBody,
} from "@/infrastructure/generated/bindings";

function mapChoices(dto: AttentionChoicesDto): AttentionChoices {
  return {
    needsYou: dto.needs_you ?? null,
    gateFailure: dto.gate_failure ?? null,
    automationFailure: dto.automation_failure ?? null,
  };
}

function toChoicesDto(own: AttentionChoices): AttentionChoicesDto {
  return {
    needs_you: own.needsYou,
    gate_failure: own.gateFailure,
    automation_failure: own.automationFailure,
  };
}

function eachProject<From, To>(all: Record<string, From>, map: (own: From) => To) {
  return Object.fromEntries(Object.entries(all).map(([id, own]) => [id, map(own)]));
}

export function mapAttentionSettings(dto: AttentionShortcutSettingsDto): AttentionSettings {
  return {
    notifyOnNeedsYou: dto.notify_on_needs_you,
    notifyOnGateFailure: dto.notify_on_gate_failure,
    notifyOnAutomationFailure: dto.notify_on_automation_failure,
    projects: eachProject(dto.projects, mapChoices),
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
    projects: eachProject(input.projects, toChoicesDto),
    shortcut_bindings: { ...input.shortcutBindings },
  };
}
