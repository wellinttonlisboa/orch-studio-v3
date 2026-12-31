import { useRouterState } from "@tanstack/react-router";
import { Inbox } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useNeedsYouSnapshot } from "@/application/useCases/needsYou/useNeedsYouSnapshot";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { railItemIsActive } from "@/domain/navigation/railActive";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { NeedsYouPopover } from "@/presentation/features/needs-you/NeedsYouPopover";
import { needsYouTooltip } from "@/presentation/features/needs-you/needsYouTooltip";
import { useNeedsYouNavigate } from "@/presentation/features/needs-you/useNeedsYouNavigate";
import { cn } from "@/presentation/lib/cn";
import { useShellNavStore } from "@/stores/shellNavStore";

export function IdeNeedsYouButton() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const snapshot = useNeedsYouSnapshot(activeProjectId);
  const go = useNeedsYouNavigate();
  const [open, setOpen] = useState(false);
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const stackedOrigin = useShellNavStore((s) => s.stackedOrigin);
  const active = railItemIsActive("/needs-you", pathname, stackedOrigin);
  const label = needsYouTooltip(snapshot.total, snapshot.destination, t, snapshot.loading);

  if (!activeProjectId) {
    return (
      <Tooltip>
        <TooltipTrigger asChild>
          <button
            type="button"
            aria-label={t("nav.needsYou")}
            data-testid="needs-you-rail"
            className="relative grid size-7 place-items-center rounded-md text-text-muted"
            disabled
          >
            <Inbox className="size-[15px]" strokeWidth={1.75} aria-hidden />
          </button>
        </TooltipTrigger>
        <TooltipContent side="right">{t("nav.needsYou")}</TooltipContent>
      </Tooltip>
    );
  }

  const button = (
    <button
      type="button"
      aria-label={label}
      aria-current={active ? "page" : undefined}
      data-testid="needs-you-rail"
      disabled={snapshot.loading}
      className={cn(
        "relative grid size-7 place-items-center rounded-md text-text-muted",
        active && "bg-frame-active text-text-primary",
      )}
      onClick={() => {
        if (snapshot.loading || snapshot.destination.type === "none") {
          return;
        }
        if (snapshot.destination.type === "choose") {
          return;
        }
        go(snapshot.destination);
      }}
    >
      <Inbox className="size-[15px]" strokeWidth={1.75} aria-hidden />
      {snapshot.total > 0 ? (
        <span className="absolute top-0.5 right-0.5 grid h-[13px] min-w-[13px] place-items-center rounded-full bg-accent-brand px-0.5 text-[9px] font-bold text-accent-brand-foreground">
          {snapshot.total}
        </span>
      ) : null}
    </button>
  );

  if (snapshot.destination.type === "choose") {
    return (
      <NeedsYouPopover items={snapshot.items} open={open} onOpenChange={setOpen}>
        {button}
      </NeedsYouPopover>
    );
  }

  return (
    <Tooltip>
      <TooltipTrigger asChild>{button}</TooltipTrigger>
      <TooltipContent side="right">{label}</TooltipContent>
    </Tooltip>
  );
}
