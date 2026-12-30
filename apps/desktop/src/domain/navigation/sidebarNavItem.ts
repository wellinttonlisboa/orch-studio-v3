import type { LucideIcon } from "lucide-react";

export type SidebarNavGroupId = "delivery" | "engineering" | "workspace";

export type SidebarNavItemId =
  | "home"
  | "missionControl"
  | "board"
  | "issues"
  | "changes"
  | "mergeRequests"
  | "journal"
  | "usage"
  | "knowledge"
  | "skills"
  | "registry"
  | "quality"
  | "projects"
  | "sprints"
  | "agents"
  | "sessions"
  | "mcp"
  | "vault"
  | "automations"
  | "doctor"
  | "settings";

export type SidebarNavItemDef = {
  id: SidebarNavItemId;
  to: string;
  labelKey: string;
  icon: LucideIcon;
  group: SidebarNavGroupId;
  canHide: boolean;
  /** Whether it is about the open project. Without one it has nothing to show. */
  needsProject: boolean;
};
