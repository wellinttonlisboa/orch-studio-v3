import { Link, useRouterState } from "@tanstack/react-router";
import type { LucideIcon } from "lucide-react";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { cn } from "@/presentation/lib/cn";

type IdeRailButtonProps = {
  to: string;
  label: string;
  icon: LucideIcon;
  testId: string;
  badge?: number;
};

export function IdeRailButton({ to, label, icon: Icon, testId, badge }: IdeRailButtonProps) {
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const active = pathname === to || (to !== "/" && pathname.startsWith(to));
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Link
          to={to}
          aria-label={label}
          aria-current={active ? "page" : undefined}
          data-testid={testId}
          className={cn(
            "relative grid size-8 place-items-center rounded-[7px] text-text-muted",
            active &&
              "bg-accent-muted text-accent-brand before:absolute before:top-1.5 before:bottom-1.5 before:-left-1.5 before:w-[3px] before:rounded-r-[3px] before:bg-accent-brand",
          )}
        >
          <Icon className="size-4" aria-hidden />
          {badge && badge > 0 ? (
            <span className="absolute top-0.5 right-0.5 grid h-3.5 min-w-3.5 place-items-center rounded-full bg-accent-brand px-0.5 text-[9px] font-bold text-accent-brand-foreground">
              {badge}
            </span>
          ) : null}
        </Link>
      </TooltipTrigger>
      <TooltipContent side="right">{label}</TooltipContent>
    </Tooltip>
  );
}
