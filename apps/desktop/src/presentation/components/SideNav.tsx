import { useIconHover } from "@animateicons/react";
import { Link, useRouterState } from "@tanstack/react-router";
import { LayoutGroup, motion } from "motion/react";
import { useTranslation } from "react-i18next";
import { NeedsYouNavSection } from "@/presentation/components/NeedsYouNavSection";
import { AnimatedIcon, type AnimatedIconName } from "@/presentation/components/ui/animated-icon";
import { Button } from "@/presentation/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { cn } from "@/presentation/lib/cn";
import { useUiStore } from "@/stores/uiStore";

const links: {
  to: string;
  key:
    | "nav.home"
    | "nav.doctor"
    | "nav.agents"
    | "nav.projects"
    | "nav.board"
    | "nav.git"
    | "nav.terminal"
    | "nav.sprints"
    | "nav.knowledge"
    | "nav.settings"
    | "nav.skills"
    | "nav.quality"
    | "nav.mcp";
  icon: AnimatedIconName;
}[] = [
  { to: "/", key: "nav.home", icon: "folder" },
  { to: "/doctor", key: "nav.doctor", icon: "refresh" },
  { to: "/agents", key: "nav.agents", icon: "search" },
  { to: "/projects", key: "nav.projects", icon: "folder" },
  { to: "/board", key: "nav.board", icon: "check" },
  { to: "/sprints", key: "nav.sprints", icon: "refresh" },
  { to: "/knowledge", key: "nav.knowledge", icon: "folder" },
  { to: "/settings", key: "nav.settings", icon: "settings" },
  { to: "/skills", key: "nav.skills", icon: "search" },
  { to: "/quality", key: "nav.quality", icon: "check" },
  { to: "/mcp", key: "nav.mcp", icon: "terminal" },
  { to: "/git", key: "nav.git", icon: "git-branch" },
  { to: "/terminal", key: "nav.terminal", icon: "terminal" },
];

function SideNavLink({
  to,
  label,
  icon,
  collapsed,
}: {
  to: string;
  label: string;
  icon: AnimatedIconName;
  collapsed: boolean;
}) {
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const active = pathname === to || (to !== "/" && pathname.startsWith(to));
  const { ref, triggerProps } = useIconHover();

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
      {...triggerProps}
    >
      {active ? (
        <motion.span
          layoutId="side-nav-active"
          className="absolute inset-0 rounded-md bg-accent-muted"
          transition={{ type: "spring", stiffness: 420, damping: 34 }}
        />
      ) : null}
      <AnimatedIcon ref={ref} name={icon} size={16} className="relative z-10 shrink-0" />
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
      <LayoutGroup id="side-nav">
        <NeedsYouNavSection collapsed={collapsed} />
        <div className="flex flex-1 flex-col gap-1 p-2">
          {links.map((item) => (
            <SideNavLink
              key={item.to}
              to={item.to}
              icon={item.icon}
              label={t(item.key)}
              collapsed={collapsed}
            />
          ))}
        </div>
      </LayoutGroup>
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
