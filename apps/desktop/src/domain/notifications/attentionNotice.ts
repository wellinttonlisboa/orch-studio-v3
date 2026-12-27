import type { AttentionItem } from "@/domain/notifications/attentionItem";
import {
  type AttentionSettings,
  generalNotice,
  type NoticeKind,
} from "@/domain/settings/attentionSettings";

function noticeKind(item: AttentionItem): NoticeKind {
  switch (item.kind) {
    case "blocked_gate":
      return "gateFailure";
    case "failed_automation":
      return "automationFailure";
    default:
      return "needsYou";
  }
}

/** Whether the person wants to hear about this item outside the window. */
export function deservesNotice(item: AttentionItem, settings: AttentionSettings): boolean {
  if (item.acknowledgedAtUnixMs !== null) {
    return false;
  }
  const kind = noticeKind(item);
  return settings.projects[item.projectId]?.[kind] ?? generalNotice(settings, kind);
}
