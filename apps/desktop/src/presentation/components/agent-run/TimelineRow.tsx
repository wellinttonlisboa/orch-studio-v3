import { ChevronDown, ChevronRight, type LucideIcon } from "lucide-react";
import { type ReactNode, useState } from "react";
import type { AgentItemState } from "@/domain/agentRun/agentRun";
import { ItemStateIcon } from "@/presentation/components/agent-run/ItemStateIcon";
import { cn } from "@/presentation/lib/cn";

type TimelineRowProps = {
  icon: LucideIcon;
  label: string;
  detail?: ReactNode;
  /** Whether the detail is code. */
  code?: boolean;
  aside?: ReactNode;
  state: AgentItemState;
  /** More about it. Without this the row does not open. */
  children?: ReactNode;
  /** Whether it shows more until the person opens or closes it. */
  startsOpen?: boolean;
};

/** One line of what the agent did. */
export function TimelineRow({
  icon: Icon,
  label,
  detail,
  code = false,
  aside,
  state,
  children,
  startsOpen = false,
}: TimelineRowProps) {
  const [picked, setPicked] = useState<boolean | null>(null);
  const open = picked ?? startsOpen;
  const opens = Boolean(children);
  const Chevron = open ? ChevronDown : ChevronRight;
  const line = (
    <>
      {opens ? (
        <Chevron className="size-3 shrink-0 text-text-muted" aria-hidden />
      ) : (
        <span className="w-3 shrink-0" />
      )}
      <Icon className="size-[15px] shrink-0 text-text-muted" aria-hidden />
      <span className="shrink-0 font-medium">{label}</span>
      <span
        className={cn(
          "min-w-0 flex-1 truncate text-[12.5px] text-text-secondary",
          code && "font-mono text-xs",
        )}
      >
        {detail}
      </span>
      <span className="shrink-0 text-xs text-text-muted tabular-nums">{aside}</span>
      <ItemStateIcon state={state} />
    </>
  );
  const look = "flex min-h-8 w-full items-center gap-2.5 px-2.5 py-1 text-left text-[13px]";
  return (
    <div
      className={cn(
        "rounded-lg border border-transparent",
        opens && open && "border-border-hairline bg-surface-elevated",
        state === "in_progress" && "border-status-blue/35 bg-status-blue/8",
      )}
      data-testid="run-timeline-row"
      data-state={state}
    >
      {opens ? (
        <button
          type="button"
          className={cn(look, "rounded-lg hover:bg-surface-interactive/60")}
          aria-expanded={open}
          onClick={() => setPicked(!open)}
        >
          {line}
        </button>
      ) : (
        <div className={look}>{line}</div>
      )}
      {opens && open ? <div className="space-y-2 pr-2.5 pb-2.5 pl-[53px]">{children}</div> : null}
    </div>
  );
}
