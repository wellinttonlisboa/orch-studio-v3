import { Link, useRouterState } from "@tanstack/react-router";
import {
  BookOpen,
  Bot,
  CalendarRange,
  FolderKanban,
  GitBranch,
  Kanban,
  LayoutDashboard,
  type LucideIcon,
  Plug,
  Settings,
  ShieldCheck,
  Sparkles,
  Stethoscope,
  Terminal,
} from "lucide-react";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";
import { NeedsYouNavSection } from "@/presentation/components/NeedsYouNavSection";
import { SideNavIcon } from "@/presentation/components/SideNavIcon";
import { SideNavProjectHeader } from "@/presentation/components/SideNavProjectHeader";
import { Button } from "@/presentation/components/ui/button";
import { Separator } from "@/presentation/components/ui/separator";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { cn } from "@/presentation/lib/cn";
import { useUiStore } from "@/stores/uiStore";

type NavKey =
  | "nav.home"
  | "nav.board"
  | "nav.sprints"
  | "nav.git"
  | "nav.terminal"
  | "nav.knowledge"
  | "nav.quality"
  | "nav.projects"
  | "nav.doctor"
  | "nav.agents"
  | "nav.skills"
  | "nav.mcp"
  | "nav.settings";

type NavItem = {
  to: string;
  key: NavKey;
  icon: LucideIcon;
};

const activeProjectLinks: NavItem[] = [
  { to: "/", key: "nav.home", icon: LayoutDashboard },
  { to: "/board", key: "nav.board", icon: Kanban },
  { to: "/sprints", key: "nav.sprints", icon: CalendarRange },
  { to: "/changes", key: "nav.git", icon: GitBranch },
  { to: "/terminal", key: "nav.terminal", icon: Terminal },
  { to: "/knowledge", key: "nav.knowledge", icon: BookOpen },
  { to: "/quality", key: "nav.quality", icon: ShieldCheck },
];

const globalLinks: NavItem[] = [
  { to: "/projects", key: "nav.projects", icon: FolderKanban },
  { to: "/doctor", key: "nav.doctor", icon: Stethoscope },
  { to: "/agents", key: "nav.agents", icon: Bot },
  { to: "/skills", key: "nav.skills", icon: Sparkles },
  { to: "/mcp", key: "nav.mcp", icon: Plug },
  { to: "/settings", key: "nav.settings", icon: Settings },
];

function SideNavLink({
  to,
  label,
  icon,
  collapsed,
}: {
  to: string;
  label: string;
  icon: LucideIcon;
  collapsed: boolean;
}) {
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const active = pathname === to || (to !== "/" && pathname.startsWith(to));

  const link = (
    <Link
      to={to}
      className={cn(
        "group relative flex items-center gap-2 rounded-md px-3 py-2 text-sm text-text-secondary transition-colors duration-motion-fast hover:text-text-primary",
        active && "text-text-primary",
        collapsed && "justify-center px-2",
      )}
      activeProps={{ className: "active" }}
      aria-current={active ? "page" : undefined}
      title={collapsed ? label : undefined}
      aria-label={collapsed ? label : undefined}
    >
      {active ? (
        <motion.span
          layoutId="side-nav-active"
          className="absolute inset-0 rounded-md bg-accent-muted"
          transition={{ type: "spring", stiffness: 420, damping: 34 }}
        />
      ) : null}
      <SideNavIcon icon={icon} />
      {collapsed ? (
        <span className="sr-only">{label}</span>
      ) : (
        <span className="relative z-10 truncate">{label}</span>
      )}
    </Link>
  );

  if (!collapsed) {
    return link;
  }

  return (
    <Tooltip>
      <TooltipTrigger asChild>{link}</TooltipTrigger>
      <TooltipContent side="right">{label}</TooltipContent>
    </Tooltip>
  );
}

function NavSection({
  title,
  items,
  collapsed,
}: {
  title: string;
  items: NavItem[];
  collapsed: boolean;
}) {
  const { t } = useTranslation();

  return (
    <div className="space-y-1">
      {collapsed ? (
        <span className="sr-only">{title}</span>
      ) : (
        <p className="px-3 pb-1 pt-2 text-[10px] font-semibold uppercase tracking-wider text-text-muted">
          {title}
        </p>
      )}
      {items.map((item) => (
        <SideNavLink
          key={item.to}
          to={item.to}
          icon={item.icon}
          label={t(item.key)}
          collapsed={collapsed}
        />
      ))}
    </div>
  );
}

export function SideNav({ collapsed }: { collapsed: boolean }) {
  const { t } = useTranslation();
  const setNavCollapsed = useUiStore((s) => s.setNavCollapsed);

  return (
    <motion.nav
      layout
      className={cn(
        "flex shrink-0 flex-col border-r border-border-hairline bg-surface-2",
        collapsed ? "w-14" : "w-52",
      )}
      aria-label={t("app.title")}
    >
      <SideNavProjectHeader collapsed={collapsed} />
      <NeedsYouNavSection collapsed={collapsed} />
      <div className="flex flex-1 flex-col gap-1 overflow-y-auto p-2">
        <NavSection
          title={t("nav.section.activeProject")}
          items={activeProjectLinks}
          collapsed={collapsed}
        />
        <Separator className="my-2" />
        <div className="mt-auto">
          <NavSection title={t("nav.section.global")} items={globalLinks} collapsed={collapsed} />
        </div>
      </div>
      <Button
        variant="outline"
        size="xs"
        animatedIcon="menu"
        className="m-2"
        aria-expanded={!collapsed}
        onClick={() => setNavCollapsed(!collapsed)}
      >
        {collapsed ? t("shell.nav.expand") : t("shell.nav.collapse")}
      </Button>
    </motion.nav>
  );
}
