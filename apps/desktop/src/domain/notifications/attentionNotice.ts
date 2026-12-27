import type { AttentionItem } from "@/domain/notifications/attentionItem";
import type { AttentionSettings } from "@/domain/settings/attentionSettings";

/** Whether the person wants to hear about this item outside the window. */
export function deservesNotice(item: AttentionItem, settings: AttentionSettings): boolean {
  if (item.acknowledgedAtUnixMs !== null || settings.mutedProjectIds.includes(item.projectId)) {
    return false;
  }
  switch (item.kind) {
    case "blocked_gate":
      return settings.notifyOnGateFailure;
    case "failed_automation":
      return settings.notifyOnAutomationFailure;
    default:
      return settings.notifyOnNeedsYou;
  }
}
