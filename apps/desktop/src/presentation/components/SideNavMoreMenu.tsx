import { Link, useRouterState } from "@tanstack/react-router";
import { MoreHorizontal } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { SidebarNavItemDef } from "@/domain/navigation/sidebarNavItem";
import { SideNavButton } from "@/presentation/components/SideNavButton";
import { SideNavIcon } from "@/presentation/components/SideNavIcon";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { cn } from "@/presentation/lib/cn";

type SideNavMoreMenuProps = {
  items: SidebarNavItemDef[];
  collapsed: boolean;
};

export function SideNavMoreMenu({ items, collapsed }: SideNavMoreMenuProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const pathname = useRouterState({ select: (s) => s.location.pathname });

  if (items.length === 0) {
    return null;
  }

  return (
    <DropdownMenu open={open} onOpenChange={setOpen}>
      <DropdownMenuTrigger asChild>
        <SideNavButton
          icon={MoreHorizontal}
          label={t("shell.sidebar.more", { count: items.length })}
          collapsed={collapsed}
          data-testid="sidebar-more-trigger"
        />
      </DropdownMenuTrigger>
      <DropdownMenuContent side="right" align="end" className="w-52">
        {items.map((item) => {
          const label = t(item.labelKey);
          const active = pathname === item.to || (item.to !== "/" && pathname.startsWith(item.to));
          return (
            <DropdownMenuItem key={item.id} asChild>
              <Link
                to={item.to}
                className={cn(active && "bg-accent-muted")}
                onClick={() => setOpen(false)}
                data-testid={`sidebar-more-link-${item.id}`}
              >
                <SideNavIcon icon={item.icon} />
                {label}
              </Link>
            </DropdownMenuItem>
          );
        })}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
