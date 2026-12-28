import { Link, useRouterState } from "@tanstack/react-router";
import {
  ChevronDown,
  ChevronRight,
  PanelLeft,
  PanelLeftClose,
  SlidersHorizontal,
} from "lucide-react";
import { motion } from "motion/react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  defaultSidebarGroupCollapsed,
  SIDEBAR_NAV_GROUPS,
  SIDEBAR_NAV_ITEMS,
} from "@/domain/navigation/sidebarNavConfig";
import type { SidebarNavGroupId, SidebarNavItemDef } from "@/domain/navigation/sidebarNavItem";
import { NeedsYouNavSection } from "@/presentation/components/NeedsYouNavSection";
import { SidebarCustomizeDialog } from "@/presentation/components/SidebarCustomizeDialog";
import { SideNavButton } from "@/presentation/components/SideNavButton";
import { SideNavIcon } from "@/presentation/components/SideNavIcon";
import { SideNavMoreMenu } from "@/presentation/components/SideNavMoreMenu";
import { sideNavItemClass } from "@/presentation/components/sideNavItemClass";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { cn } from "@/presentation/lib/cn";
import { useUiStore } from "@/stores/uiStore";

function SideNavLink({
  item,
  label,
  collapsed,
}: {
  item: SidebarNavItemDef;
  label: string;
  collapsed: boolean;
}) {
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const active = pathname === item.to || (item.to !== "/" && pathname.startsWith(item.to));

  const link = (
    <Link
      to={item.to}
      className={sideNavItemClass(
        collapsed,
        active ? "font-semibold text-primary-foreground hover:text-primary-foreground" : undefined,
      )}
      activeProps={{ className: "active" }}
      aria-current={active ? "page" : undefined}
      data-testid={`sidebar-nav-${item.id}`}
      aria-label={collapsed ? label : undefined}
    >
      {active ? (
        <motion.span
          layoutId="side-nav-active"
          className="absolute inset-0 rounded-[inherit] bg-primary bg-(image:--cta-gradient) shadow-(--cta-shadow)"
          transition={{ type: "spring", stiffness: 420, damping: 34 }}
        />
      ) : null}
      <SideNavIcon icon={item.icon} size={collapsed ? 19 : 16} />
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

function SideNavGroup({
  group,
  items,
  collapsed,
  groupCollapsed,
  onToggleGroup,
}: {
  group: SidebarNavGroupId;
  items: SidebarNavItemDef[];
  collapsed: boolean;
  groupCollapsed: boolean;
  onToggleGroup: () => void;
}) {
  const { t } = useTranslation();
  const title = t(`nav.section.${group}`);

  if (items.length === 0) {
    return null;
  }

  const showItems = collapsed || !groupCollapsed;

  return (
    <div className="space-y-0.5" data-testid={`sidebar-group-${group}`}>
      {collapsed ? (
        <span className="sr-only">{title}</span>
      ) : (
        <button
          type="button"
          className="flex w-full items-center gap-1 px-2.5 pb-0.5 pt-1 text-left text-[10px] font-semibold uppercase tracking-wider text-text-muted"
          aria-expanded={!groupCollapsed}
          data-testid={`sidebar-group-toggle-${group}`}
          onClick={onToggleGroup}
        >
          {groupCollapsed ? (
            <ChevronRight className="size-3" aria-hidden />
          ) : (
            <ChevronDown className="size-3" aria-hidden />
          )}
          {title}
        </button>
      )}
      {showItems
        ? items.map((item) => (
            <SideNavLink key={item.id} item={item} label={t(item.labelKey)} collapsed={collapsed} />
          ))
        : null}
    </div>
  );
}

export function SideNav() {
  const { t } = useTranslation();
  const sidebarMode = useUiStore((s) => s.sidebarMode);
  const setSidebarMode = useUiStore((s) => s.setSidebarMode);
  const hiddenIds = useUiStore((s) => s.hiddenSidebarNavItemIds);
  const storedGroupCollapsed = useUiStore((s) => s.sidebarGroupsCollapsed);
  const sidebarGroupsCollapsed = useMemo(
    () => ({ ...defaultSidebarGroupCollapsed(), ...storedGroupCollapsed }),
    [storedGroupCollapsed],
  );
  const toggleSidebarGroup = useUiStore((s) => s.toggleSidebarGroup);
  const collapsed = sidebarMode === "rail";
  const [customizeOpen, setCustomizeOpen] = useState(false);

  const { visibleByGroup, hiddenItems } = useMemo(() => {
    const hidden = new Set(hiddenIds);
    const visible = SIDEBAR_NAV_ITEMS.filter((item) => !hidden.has(item.id));
    const hiddenItems = SIDEBAR_NAV_ITEMS.filter((item) => hidden.has(item.id));
    const visibleByGroup = Object.fromEntries(
      SIDEBAR_NAV_GROUPS.map((group) => [group, visible.filter((item) => item.group === group)]),
    ) as Record<SidebarNavGroupId, SidebarNavItemDef[]>;
    return { visibleByGroup, hiddenItems };
  }, [hiddenIds]);

  const toggleMode = () => {
    setSidebarMode(collapsed ? "expanded" : "rail");
  };

  return (
    <motion.nav
      layout
      className={cn(
        "flex shrink-0 flex-col border-r border-border-hairline bg-surface-docked/70",
        collapsed ? "w-14" : "w-[var(--spacing-sidebar)]",
      )}
      aria-label={t("app.title")}
      data-testid="app-sidebar"
    >
      <NeedsYouNavSection collapsed={collapsed} />
      <div className={cn("relative min-h-0 flex-1 p-2 pb-3", collapsed && "px-1")}>
        <ScrollArea className="h-full min-h-0" data-testid="sidebar-nav-scroll">
          <div className={cn("flex flex-col gap-0.5", collapsed ? "gap-1" : "pr-1")}>
            {SIDEBAR_NAV_GROUPS.map((group) => (
              <SideNavGroup
                key={group}
                group={group}
                items={visibleByGroup[group]}
                collapsed={collapsed}
                groupCollapsed={sidebarGroupsCollapsed[group]}
                onToggleGroup={() => toggleSidebarGroup(group)}
              />
            ))}
          </div>
        </ScrollArea>
        <motion.span
          aria-hidden
          className="pointer-events-none absolute inset-x-0 bottom-0 h-5 bg-gradient-to-t from-surface-docked to-transparent"
        />
      </div>
      <div className="space-y-0.5 border-t border-border-hairline p-2">
        <SideNavMoreMenu items={hiddenItems} collapsed={collapsed} />
        <SideNavButton
          icon={SlidersHorizontal}
          label={t("shell.sidebar.customize.open")}
          collapsed={collapsed}
          data-testid="sidebar-customize-open"
          onClick={() => setCustomizeOpen(true)}
        />
        <SideNavButton
          icon={collapsed ? PanelLeft : PanelLeftClose}
          label={t(collapsed ? "shell.nav.expand" : "shell.nav.collapse")}
          collapsed={collapsed}
          data-testid="sidebar-mode-toggle"
          aria-expanded={!collapsed}
          onClick={toggleMode}
        />
      </div>
      <SidebarCustomizeDialog open={customizeOpen} onOpenChange={setCustomizeOpen} />
    </motion.nav>
  );
}
