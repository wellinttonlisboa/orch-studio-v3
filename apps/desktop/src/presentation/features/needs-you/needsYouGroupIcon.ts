import {
  Bell,
  FolderGit2,
  Kanban,
  type LucideIcon,
  MessageSquare,
  ShieldAlert,
  Stethoscope,
} from "lucide-react";
import type { NeedsYouGroup } from "@/domain/needsYou/needsYouGroup";

const ICONS: Record<NeedsYouGroup, LucideIcon> = {
  health: Stethoscope,
  board: Kanban,
  conversations: MessageSquare,
  attention: Bell,
  permissions: ShieldAlert,
  worktree: FolderGit2,
};

/** The mark of a Needs you group. */
export function needsYouGroupIcon(group: NeedsYouGroup): LucideIcon {
  return ICONS[group];
}
