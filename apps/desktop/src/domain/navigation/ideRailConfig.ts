import type { LucideIcon } from "lucide-react";
import {
  BookOpen,
  FolderGit2,
  Inbox,
  Kanban,
  LayoutDashboard,
  Radar,
  Settings,
} from "lucide-react";
import { SIDEBAR_NAV_ITEMS } from "@/domain/navigation/sidebarNavConfig";
import type { SidebarNavItemDef } from "@/domain/navigation/sidebarNavItem";

export type IdeRailItemId =
  "needsYou" | "overview" | "workspaces" | "missionControl" | "board" | "docs" | "settings";

export type IdeRailItem = {
  id: IdeRailItemId;
  to: string;
  labelKey: string;
  icon: LucideIcon;
};

export const IDE_RAIL_ITEMS: IdeRailItem[] = [
  { id: "needsYou", to: "/needs-you", labelKey: "nav.needsYou", icon: Inbox },
  { id: "overview", to: "/", labelKey: "ide.rail.overview", icon: LayoutDashboard },
  { id: "workspaces", to: "/workspaces", labelKey: "ide.rail.workspaces", icon: FolderGit2 },
  {
    id: "missionControl",
    to: "/mission-control",
    labelKey: "nav.mission-control",
    icon: Radar,
  },
  { id: "board", to: "/board", labelKey: "nav.board", icon: Kanban },
  { id: "docs", to: "/knowledge", labelKey: "ide.rail.docs", icon: BookOpen },
];

export const IDE_RAIL_SETTINGS: IdeRailItem = {
  id: "settings",
  to: "/settings",
  labelKey: "nav.settings",
  icon: Settings,
};

const RAIL_NAV_IDS = new Set(["missionControl", "board", "knowledge", "settings", "home"]);

/** Screens that left the rail and stay reachable from overflow, ⌘K, and Settings. */
export function overflowNavItems(hasProject: boolean): SidebarNavItemDef[] {
  return SIDEBAR_NAV_ITEMS.filter((item) => {
    if (RAIL_NAV_IDS.has(item.id)) {
      return item.id === "home";
    }
    return hasProject || !item.needsProject;
  });
}
