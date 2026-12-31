import { Link, useRouterState } from "@tanstack/react-router";
import { MoreHorizontal } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { useHasProject } from "@/application/useCases/useHasProject";
import { overflowNavItems } from "@/domain/navigation/ideRailConfig";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { RunActionButton } from "@/presentation/features/actions/RunActionButton";
import { cn } from "@/presentation/lib/cn";

const MENU_EXIT_WAIT_MS = 400;

function openWhenMenuExitFinishes(setOpen: (open: boolean) => void) {
  const started = performance.now();
  const attempt = () => {
    const leaving = document.querySelector("[data-slot='dropdown-menu-content']");
    if (leaving && performance.now() - started < MENU_EXIT_WAIT_MS) {
      requestAnimationFrame(attempt);
      return;
    }
    setOpen(true);
  };
  attempt();
}

export function IdeOverflowMenu() {
  const { t } = useTranslation();
  const hasProject = useHasProject();
  const { activeProjectId } = useActiveProject();
  const items = overflowNavItems(hasProject);
  const [open, setOpen] = useState(false);
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const label = t("ide.rail.more");

  useEffect(() => {
    if (pathname) {
      setOpen(false);
    }
  }, [pathname]);

  return (
    <DropdownMenu
      modal={false}
      open={open}
      onOpenChange={(next) => {
        if (next) {
          openWhenMenuExitFinishes(setOpen);
          return;
        }
        setOpen(false);
      }}
    >
      <DropdownMenuTrigger asChild>
        <button
          type="button"
          aria-label={label}
          data-testid="sidebar-more-trigger"
          className="grid size-7 place-items-center rounded-md text-text-muted hover:bg-frame-hover"
        >
          <MoreHorizontal className="size-[15px]" strokeWidth={1.75} aria-hidden />
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent
        side="right"
        align="start"
        className="w-56"
        onCloseAutoFocus={(event) => event.preventDefault()}
      >
        {items.map((item) => {
          const itemLabel = t(item.labelKey);
          const active = pathname === item.to || (item.to !== "/" && pathname.startsWith(item.to));
          const Icon = item.icon;
          return (
            <DropdownMenuItem key={item.id} asChild>
              <Link
                to={item.to}
                className={cn(active && "bg-accent-muted")}
                onClick={() => setOpen(false)}
                data-testid={`sidebar-more-link-${item.id}`}
              >
                <Icon className="size-4" aria-hidden />
                {itemLabel}
              </Link>
            </DropdownMenuItem>
          );
        })}
        <DropdownMenuItem asChild>
          <Link
            to="/needs-you"
            onClick={() => setOpen(false)}
            data-testid="sidebar-more-link-needsYou"
          >
            {t("nav.needsYou")}
          </Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link
            to="/initiatives"
            onClick={() => setOpen(false)}
            data-testid="sidebar-more-link-initiatives"
          >
            {t("nav.initiatives")}
          </Link>
        </DropdownMenuItem>
        {activeProjectId ? (
          <div className="px-2 py-1">
            <RunActionButton projectId={activeProjectId} />
          </div>
        ) : null}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
