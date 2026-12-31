import type { ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

type SectionHeaderProps = {
  title: ReactNode;
  meta?: ReactNode;
  actions?: ReactNode;
  className?: string;
};

/** Flat section title used by the sidebar, pipeline, and worktree blocks. */
export function SectionHeader({ title, meta, actions, className }: SectionHeaderProps) {
  return (
    <div className={cn("flex h-8 items-center justify-between gap-2 px-1.5", className)}>
      <span className="text-[12px] font-semibold text-text-muted">{title}</span>
      <span className="flex items-center gap-1 text-[11.5px] text-text-muted">
        {meta}
        {actions}
      </span>
    </div>
  );
}
