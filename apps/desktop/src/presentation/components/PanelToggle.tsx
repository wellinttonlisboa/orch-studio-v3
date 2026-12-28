import type { LucideIcon } from "lucide-react";
import { Button } from "@/presentation/components/ui/button";
import { Kbd } from "@/presentation/components/ui/kbd";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { cn } from "@/presentation/lib/cn";

type PanelToggleProps = {
  icon: LucideIcon;
  label: string;
  open: boolean;
  /** How many things the panel has. */
  count?: number;
  shortcut?: string;
  onToggle: () => void;
  "data-testid"?: string;
};

/** Shows or hides a panel around the page. */
export function PanelToggle(props: PanelToggleProps) {
  const { icon: Icon, label, open, count = 0, shortcut, onToggle, "data-testid": testId } = props;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          size="icon-sm"
          variant="ghost"
          className={cn("relative", open && "bg-surface-interactive")}
          aria-label={label}
          aria-expanded={open}
          onClick={onToggle}
          data-testid={testId}
        >
          <Icon aria-hidden />
          {count > 0 ? (
            <span className="absolute top-0 right-0 grid h-[15px] min-w-[15px] place-items-center rounded-full bg-status-blue px-1 text-[10px] font-bold text-surface-docked">
              {count}
            </span>
          ) : null}
        </Button>
      </TooltipTrigger>
      <TooltipContent side="bottom" sideOffset={6} className="flex items-center gap-2">
        {label}
        {shortcut ? <Kbd>{shortcut}</Kbd> : null}
      </TooltipContent>
    </Tooltip>
  );
}
