import type { AttentionItem } from "@/domain/notifications/attentionItem";
import type { AttentionSettings } from "@/domain/settings/attentionSettings";

/** Whether the person wants to hear about this item outside the window. */
export function deservesNotice(item: AttentionItem, settings: AttentionSettings): boolean {
  if (item.acknowledgedAtUnixMs !== null || settings.mutedProjectIds.includes(item.projectId)) {
    return false;
  }
  return item.kind === "blocked_gate" ? settings.notifyOnGateFailure : settings.notifyOnNeedsYou;
}
