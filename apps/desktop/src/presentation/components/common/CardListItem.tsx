import type { ReactNode } from "react";
import { StageBadge } from "@/presentation/components/common/StageBadge";
import { StatusDot, type StatusDotTone } from "@/presentation/components/common/StatusDot";
import { cn } from "@/presentation/lib/cn";

type CardListItemProps = {
  title: string;
  meta?: string;
  stage?: string;
  detail?: string;
  tone?: StatusDotTone;
  selected?: boolean;
  density?: "tree" | "list";
  testId?: string;
  onSelect: () => void;
  trailing?: ReactNode;
};

/** One card row for the workspace tree, stacked list, and Needs you. */
export function CardListItem({
  title,
  meta,
  stage,
  detail,
  tone = "muted",
  selected = false,
  density = "tree",
  testId,
  onSelect,
  trailing,
}: CardListItemProps) {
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
          <span className="font-mono">{title.split(" · ")[0]}</span>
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
