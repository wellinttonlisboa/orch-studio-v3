import { cva, type VariantProps } from "class-variance-authority";
import type { HTMLAttributes } from "react";
import type { CardStatus } from "@/domain/board/cardStatus";
import { Badge } from "@/presentation/components/ui/badge";
import { cn } from "@/presentation/lib/cn";

const statusPillVariants = cva("rounded-full font-semibold uppercase tracking-wide", {
  variants: {
    status: {
      with_agent: "border-primary/40 bg-primary/10 text-foreground",
      with_you: "border-destructive/40 bg-destructive/10 text-destructive",
      waiting: "border-border text-muted-foreground",
      staging: "border-board-staging-accent/45 bg-board-staging-accent/12 text-foreground",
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
    status: CardStatus;
  };

/** Kanban status chip composed from official shadcn/ui `Badge`. */
export function StatusPill({ className, status, density, ...props }: StatusPillProps) {
  return (
    <Badge
      data-slot="status-pill"
      variant="outline"
      className={cn(statusPillVariants({ status, density }), className)}
      {...props}
    />
  );
}
