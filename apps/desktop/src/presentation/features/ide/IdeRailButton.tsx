import { Link, useRouterState } from "@tanstack/react-router";
import type { LucideIcon } from "lucide-react";
import { railItemIsActive } from "@/domain/navigation/railActive";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { cn } from "@/presentation/lib/cn";
import { useShellNavStore } from "@/stores/shellNavStore";

type IdeRailButtonProps = {
  to: string;
  label: string;
  icon: LucideIcon;
  testId: string;
  badge?: number;
};

export function IdeRailButton({ to, label, icon: Icon, testId, badge }: IdeRailButtonProps) {
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const stackedOrigin = useShellNavStore((s) => s.stackedOrigin);
  const active = railItemIsActive(to, pathname, stackedOrigin);
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Link
          to={to}
          activeOptions={{ exact: true }}
          aria-label={label}
          aria-current={active ? "page" : undefined}
          data-testid={testId}
          className={cn(
            "relative grid size-7 place-items-center rounded-md text-text-muted",
            active && "bg-frame-active text-text-primary",
          )}
        >
          <Icon className="size-[15px]" strokeWidth={1.75} aria-hidden />
          {badge && badge > 0 ? (
            <span className="absolute top-0.5 right-0.5 grid h-[13px] min-w-[13px] place-items-center rounded-full bg-accent-brand px-0.5 text-[9px] font-bold text-accent-brand-foreground">
              {badge}
            </span>
          ) : null}
        </Link>
      </TooltipTrigger>
      <TooltipContent side="right">{label}</TooltipContent>
    </Tooltip>
  );
}
