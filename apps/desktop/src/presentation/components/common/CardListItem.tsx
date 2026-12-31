import { GitBranch } from "lucide-react";
import type { DragEvent, ReactNode } from "react";
import { StageBadge } from "@/presentation/components/common/StageBadge";
import { StatusDot, type StatusDotTone } from "@/presentation/components/common/StatusDot";
import { cn } from "@/presentation/lib/cn";

type CardListItemProps = {
  title: string;
  idLabel?: string;
  meta?: string;
  stage?: string;
  detail?: string;
  branch?: string | null;
  tone?: StatusDotTone;
  selected?: boolean;
  density?: "tree" | "list" | "board";
  testId?: string;
  cardId?: string;
  draggable?: boolean;
  onSelect: () => void;
  trailing?: ReactNode;
};

/** One card row for the workspace tree, stacked list, Needs you, and the board. */
export function CardListItem({
  title,
  idLabel,
  meta,
  stage,
  detail,
  branch,
  tone = "muted",
  selected = false,
  density = "tree",
  testId,
  cardId,
  draggable = false,
  onSelect,
  trailing,
}: CardListItemProps) {
  if (density === "board") {
    const displayId = idLabel ?? title.split(" · ")[0];
    const displayTitle = title.includes(" · ") ? title.slice(title.indexOf(" · ") + 3) : title;
    const onDragStart = (event: DragEvent<HTMLElement>) => {
      if (cardId) {
        event.dataTransfer.setData("text/card-id", cardId);
      }
    };
    return (
      <article
        data-testid={testId ?? "kanban-card"}
        data-card-id={cardId}
        draggable={draggable}
        onDragStart={onDragStart}
        className={cn(
          "flex flex-col gap-1.5 rounded-[10px] bg-surface-elevated px-[11px] py-2.5 shadow-[0_0_0_1px_rgba(10,10,10,0.07),0_1px_2px_rgba(0,0,0,0.03)]",
          selected && "ring-2 ring-accent-brand/20",
        )}
      >
        <button type="button" className="flex w-full flex-col gap-1.5 text-left" onClick={onSelect}>
          <span className="flex items-center justify-between gap-2 font-mono text-[11px] text-text-faint">
            <span>{displayId}</span>
            {stage ? (
              <span data-testid="kanban-card-stage">
                <StageBadge label={stage} />
              </span>
            ) : null}
          </span>
          <span className="text-[12.5px] font-medium leading-snug text-text-primary">
            {displayTitle}
          </span>
          {branch ? (
            <span
              className="flex min-w-0 items-center gap-1 truncate font-mono text-[11px] text-text-muted"
              data-testid="kanban-card-branch"
            >
              <GitBranch className="size-[11px] shrink-0" aria-hidden />
              {branch}
            </span>
          ) : null}
          <span className="text-[11px] text-text-muted" data-testid="kanban-card-diff">
            {detail ?? meta}
          </span>
        </button>
      </article>
    );
  }

  if (density === "list") {
    return (
      <button
        type="button"
        onClick={onSelect}
        data-testid={testId}
        className={cn(
          "flex w-full flex-col gap-0.5 border-b border-border-subtle px-3.5 py-2.5 text-left",
          selected && "bg-surface-docked",
        )}
      >
        <span className="flex items-center justify-between gap-2 text-[11px] text-text-faint">
          <span className="font-mono">{idLabel ?? title.split(" · ")[0]}</span>
          {stage ? <StageBadge label={stage} /> : null}
        </span>
        <span className="text-[12.5px] font-medium text-text-primary">
          {title.includes(" · ") ? title.slice(title.indexOf(" · ") + 3) : title}
        </span>
        <span className="flex items-center gap-1.5 text-[11px] text-text-muted">
          <StatusDot tone={tone} />
          <span>{detail ?? meta}</span>
        </span>
      </button>
    );
  }

  return (
    <button
      type="button"
      onClick={onSelect}
      data-testid={testId}
      className={cn(
        "flex h-[30px] w-full items-center gap-1.5 rounded-md pr-2 pl-6 text-left text-[13px] text-text-muted",
        selected && "bg-frame-active font-medium text-text-primary",
      )}
    >
      <StatusDot tone={tone} />
      <span className="min-w-0 flex-1 truncate">{title}</span>
      {trailing ??
        (meta ? (
          <span className="shrink-0 font-mono text-[11px] text-text-faint">{meta}</span>
        ) : null)}
    </button>
  );
}
