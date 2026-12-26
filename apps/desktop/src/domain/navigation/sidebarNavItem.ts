import type { LucideIcon } from "lucide-react";

export type SidebarNavGroupId = "delivery" | "engineering" | "workspace";

export type SidebarNavItemId =
  | "home"
  | "board"
  | "changes"
  | "terminal"
  | "knowledge"
  | "skills"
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
};
