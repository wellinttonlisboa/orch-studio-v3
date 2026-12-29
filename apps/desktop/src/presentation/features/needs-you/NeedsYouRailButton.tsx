import { Inbox } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { NeedsYouDestination } from "@/domain/needsYou/needsYouDestination";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { NeedsYouCountBadge } from "@/presentation/features/needs-you/NeedsYouCountBadge";
import { NeedsYouPopover } from "@/presentation/features/needs-you/NeedsYouPopover";
import { needsYouTooltip } from "@/presentation/features/needs-you/needsYouTooltip";
import { useNeedsYouNavigate } from "@/presentation/features/needs-you/useNeedsYouNavigate";
import { cn } from "@/presentation/lib/cn";

type NeedsYouRailButtonProps = {
  items: NeedsYouItem[];
  destination: NeedsYouDestination;
  total: number;
  loading: boolean;
};

/** The Inbox control of the collapsed sidebar. */
export function NeedsYouRailButton({
  items,
  destination,
  total,
  loading,
}: NeedsYouRailButtonProps) {
  const { t } = useTranslation();
  const go = useNeedsYouNavigate();
  const [open, setOpen] = useState(false);
  const label = needsYouTooltip(total, destination, t, loading);
  const active = destination.type === "choose" && open;
  const idle = total === 0 || loading;

  const button = (
    <button
      type="button"
      aria-label={label}
      data-testid="needs-you-rail"
      disabled={loading}
      className={cn(
        "relative mx-auto mt-2 grid size-[38px] place-items-center rounded-[11px]",
        idle && "text-text-muted hover:bg-surface-interactive hover:text-text-secondary",
        !idle &&
          !active &&
          "bg-surface-interactive/80 text-accent-brand hover:bg-surface-interactive hover:text-accent-brand",
        active && "bg-accent-brand text-accent-brand-foreground hover:bg-accent-brand",
      )}
      onClick={() => {
        if (loading || destination.type === "none" || destination.type === "loading") {
          return;
        }
        if (destination.type === "choose") {
          return;
        }
        go(destination);
      }}
    >
      <Inbox className="size-[19px]" aria-hidden />
      {total > 0 ? <NeedsYouCountBadge count={total} className="absolute -right-1 -top-1" /> : null}
    </button>
  );

  if (destination.type === "choose") {
    return (
      <NeedsYouPopover items={items} open={open} onOpenChange={setOpen}>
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
