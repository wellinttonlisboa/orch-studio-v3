import { cva, type VariantProps } from "class-variance-authority";
import type { HTMLAttributes } from "react";
import type { BoardColumn } from "@/domain/board/boardColumn";
import { Badge } from "@/presentation/components/ui/badge";
import { cn } from "@/presentation/lib/cn";

const statusPillVariants = cva("rounded-full font-semibold uppercase tracking-wide", {
  variants: {
    column: {
      needs_you: "border-destructive/40 bg-destructive/10 text-destructive",
      working: "border-primary/40 bg-primary/10 text-foreground",
      waiting: "border-border text-muted-foreground",
      in_review: "border-board-staging-accent/45 bg-board-staging-accent/12 text-foreground",
      done: "border-project-ready-accent/40 bg-state-success-from text-foreground",
    },
    density: {
      default: "px-2.5 py-0.5 text-[10px]",
      compact: "px-1.5 py-0.5 text-[9px]",
    },
  },
  defaultVariants: {
    density: "default",
  },
});

type StatusPillProps = HTMLAttributes<HTMLSpanElement> &
  VariantProps<typeof statusPillVariants> & {
    column: BoardColumn;
  };

/** Kanban status chip composed from official shadcn/ui `Badge`. */
export function StatusPill({ className, column, density, ...props }: StatusPillProps) {
  return (
    <Badge
      data-slot="status-pill"
      variant="outline"
      className={cn(statusPillVariants({ column, density }), className)}
      {...props}
    />
  );
}
