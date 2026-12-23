import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import type { CardStatus } from "@/domain/board/cardStatus";
import { SurfaceCard } from "@/presentation/components/ui/surface-card";
import { cn } from "@/presentation/lib/cn";

const boardColumnVariants = cva("min-h-48 gap-2", {
  variants: {
    status: {
      backlog: "border-t-[3px] border-t-border",
      in_progress: "border-t-[3px] border-t-primary/70",
      blocked: "border-t-[3px] border-t-destructive",
      done: "border-t-[3px] border-t-emerald-500/70",
    },
  },
});

type BoardColumnProps = ComponentProps<typeof SurfaceCard> &
  VariantProps<typeof boardColumnVariants> & {
    status: CardStatus;
  };

/** Kanban column composed from shadcn-derived `SurfaceCard`. */
function BoardColumn({ className, status, ...props }: BoardColumnProps) {
  return (
    <SurfaceCard
      data-slot="board-column"
      variant="surface"
      padding="sm"
      className={cn("flex flex-col", boardColumnVariants({ status }), className)}
      {...props}
    />
  );
}

export { BoardColumn, boardColumnVariants };
