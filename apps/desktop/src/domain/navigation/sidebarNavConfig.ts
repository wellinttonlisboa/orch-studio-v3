import {
  BookOpen,
  Bot,
  CalendarRange,
  ChartColumn,
  FolderKanban,
  GitBranch,
  GitPullRequest,
  Kanban,
  LayoutDashboard,
  Library,
  Lock,
  MessageSquare,
  NotebookText,
  Plug,
  Radar,
  Settings,
  ShieldCheck,
  Sparkles,
  Stethoscope,
  Ticket,
  Zap,
} from "lucide-react";

import type { SidebarNavGroupId, SidebarNavItemDef, SidebarNavItemId } from "./sidebarNavItem";

export const SIDEBAR_NAV_GROUPS: SidebarNavGroupId[] = ["delivery", "engineering", "workspace"];

export const SIDEBAR_NAV_ITEMS: SidebarNavItemDef[] = [
  {
    id: "home",
    to: "/",
    labelKey: "nav.home",
    icon: LayoutDashboard,
    group: "delivery",
    canHide: false,
    needsProject: false,
  },
  {
    id: "missionControl",
    to: "/mission-control",
    labelKey: "nav.mission-control",
    icon: Radar,
    group: "delivery",
    canHide: false,
    needsProject: false,
  },
  {
    id: "board",
    to: "/board",
    labelKey: "nav.board",
    icon: Kanban,
    group: "delivery",
    canHide: false,
    needsProject: true,
  },
  {
    id: "issues",
    to: "/issues",
    labelKey: "nav.issues",
    icon: Ticket,
    group: "delivery",
    canHide: true,
    needsProject: true,
  },
  {
    id: "changes",
    to: "/changes",
    labelKey: "nav.git",
    icon: GitBranch,
    group: "delivery",
    canHide: true,
    needsProject: true,
  },
  {
    id: "mergeRequests",
    to: "/merge-requests",
    labelKey: "nav.mergeRequests",
    icon: GitPullRequest,
    group: "delivery",
    canHide: true,
    needsProject: true,
  },
  {
    id: "journal",
    to: "/journal",
    labelKey: "nav.journal",
    icon: NotebookText,
    group: "delivery",
    canHide: true,
    needsProject: true,
  },
  {
    id: "usage",
    to: "/usage",
    labelKey: "nav.usage",
    icon: ChartColumn,
    group: "delivery",
    canHide: true,
    needsProject: true,
  },
  {
    id: "knowledge",
    to: "/knowledge",
    labelKey: "nav.knowledge",
    icon: BookOpen,
    group: "engineering",
    canHide: true,
    needsProject: true,
  },
  {
    id: "skills",
    to: "/skills",
    labelKey: "nav.skills",
    icon: Sparkles,
    group: "engineering",
    canHide: true,
    needsProject: true,
  },
  {
    id: "registry",
    to: "/registry",
    labelKey: "nav.registry",
    icon: Library,
    group: "engineering",
    canHide: true,
    needsProject: true,
  },
  {
    id: "quality",
    to: "/quality",
    labelKey: "nav.quality",
    icon: ShieldCheck,
    group: "engineering",
    canHide: true,
    needsProject: true,
  },
  {
    id: "projects",
    to: "/projects",
    labelKey: "nav.projects",
    icon: FolderKanban,
    group: "workspace",
    canHide: false,
    needsProject: false,
  },
  {
    id: "sprints",
    to: "/sprints",
    labelKey: "nav.sprints",
    icon: CalendarRange,
    group: "workspace",
    canHide: true,
    needsProject: true,
  },
  {
    id: "agents",
    to: "/agents",
    labelKey: "nav.agents",
    icon: Bot,
    group: "workspace",
    canHide: true,
    needsProject: false,
  },
  {
    id: "sessions",
    to: "/sessions",
    labelKey: "nav.sessions",
    icon: MessageSquare,
    group: "workspace",
    canHide: true,
    needsProject: true,
  },
  {
    id: "mcp",
    to: "/mcp",
    labelKey: "nav.mcp",
    icon: Plug,
    group: "workspace",
    canHide: true,
    needsProject: false,
  },
  {
    id: "vault",
    to: "/vault",
    labelKey: "nav.vault",
    icon: Lock,
    group: "workspace",
    canHide: true,
    needsProject: true,
  },
  {
    id: "automations",
    to: "/automations",
    labelKey: "nav.automations",
    icon: Zap,
    group: "workspace",
    canHide: true,
    needsProject: false,
  },
  {
    id: "doctor",
    to: "/doctor",
    labelKey: "nav.doctor",
    icon: Stethoscope,
    group: "workspace",
    canHide: true,
    needsProject: false,
  },
  {
    id: "settings",
    to: "/settings",
    labelKey: "nav.settings",
    icon: Settings,
    group: "workspace",
    canHide: false,
    needsProject: false,
  },
];

const navById = new Map(SIDEBAR_NAV_ITEMS.map((item) => [item.id, item]));

export function sidebarNavItemById(id: SidebarNavItemId): SidebarNavItemDef | undefined {
  return navById.get(id);
}

/** What the navigation has: the project is the context of most of it. */
export function navItemsFor(hasProject: boolean): SidebarNavItemDef[] {
  return SIDEBAR_NAV_ITEMS.filter((item) => hasProject || !item.needsProject);
}

/** Whether a page is about the open project. */
export function pageNeedsProject(pathname: string): boolean {
  return SIDEBAR_NAV_ITEMS.some(
    ({ needsProject, to }) => needsProject && (pathname === to || pathname.startsWith(`${to}/`)),
  );
}

export function defaultSidebarGroupCollapsed(): Record<SidebarNavGroupId, boolean> {
  return { delivery: false, engineering: false, workspace: false };
}
