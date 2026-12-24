import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import type { CardStatus } from "@/domain/board/cardStatus";
import { Card } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

const boardColumnVariants = cva("min-h-48 gap-2", {
  variants: {
    status: {
      with_agent: "border-t-[3px] border-t-primary/70",
      with_you: "border-t-[3px] border-t-destructive/80",
      waiting: "border-t-[3px] border-t-border",
      staging: "border-t-[3px] border-t-board-staging-accent",
      done: "border-t-[3px] border-t-project-ready-accent/80",
    },
  },
});

type BoardColumnProps = ComponentProps<typeof Card> &
  VariantProps<typeof boardColumnVariants> & {
    status: CardStatus;
  };

/** Kanban column derived from official shadcn/ui `Card`. */
function BoardColumn({ className, status, ...props }: BoardColumnProps) {
  return (
    <Card
      data-slot="board-column"
      data-testid={`board-column-${status}`}
      className={cn(
        "flex flex-col gap-4 border-border/50 bg-card px-4 py-4 shadow-sm",
        boardColumnVariants({ status }),
        className,
      )}
      {...props}
    />
  );
}

export { BoardColumn, boardColumnVariants };
