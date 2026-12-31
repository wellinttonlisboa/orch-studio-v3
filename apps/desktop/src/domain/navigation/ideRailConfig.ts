import type { LucideIcon } from "lucide-react";
import { BookOpen, FolderGit2, Inbox, Kanban, Radar, Settings } from "lucide-react";
import { SIDEBAR_NAV_ITEMS } from "@/domain/navigation/sidebarNavConfig";
import type { SidebarNavItemDef } from "@/domain/navigation/sidebarNavItem";

export type IdeRailItemId =
  "workspace" | "missionControl" | "needsYou" | "board" | "knowledge" | "settings";

export type IdeRailItem = {
  id: IdeRailItemId;
  to: string;
  labelKey: string;
  icon: LucideIcon;
};

export const IDE_RAIL_ITEMS: IdeRailItem[] = [
  { id: "workspace", to: "/", labelKey: "ide.rail.workspace", icon: FolderGit2 },
  {
    id: "missionControl",
    to: "/mission-control",
    labelKey: "nav.mission-control",
    icon: Radar,
  },
  { id: "needsYou", to: "/", labelKey: "nav.needsYou", icon: Inbox },
  { id: "board", to: "/board", labelKey: "nav.board", icon: Kanban },
  { id: "knowledge", to: "/knowledge", labelKey: "ide.rail.knowledge", icon: BookOpen },
];

export const IDE_RAIL_SETTINGS: IdeRailItem = {
  id: "settings",
  to: "/settings",
  labelKey: "nav.settings",
  icon: Settings,
};

const RAIL_NAV_IDS = new Set(["missionControl", "board", "knowledge", "settings"]);

/** Screens that left the rail and stay reachable from overflow, ⌘K, and Settings. */
export function overflowNavItems(hasProject: boolean): SidebarNavItemDef[] {
  return SIDEBAR_NAV_ITEMS.filter((item) => {
    if (RAIL_NAV_IDS.has(item.id)) {
      return false;
    }
    if (item.id === "home") {
      return true;
    }
    return hasProject || !item.needsProject;
  });
}
