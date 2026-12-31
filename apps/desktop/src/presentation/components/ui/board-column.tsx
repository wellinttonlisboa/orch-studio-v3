import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps, ReactNode } from "react";
import { type BoardColumn as BoardColumnId, boardColumnTestId } from "@/domain/board/boardColumn";
import { Card } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

const boardColumnVariants = cva("min-h-48 gap-2", {
  variants: {
    column: {
      needs_you: "border-t-[3px] border-t-destructive/80",
      working: "border-t-[3px] border-t-primary/70",
      waiting: "border-t-[3px] border-t-border",
      in_review: "border-t-[3px] border-t-board-staging-accent",
      done: "border-t-[3px] border-t-project-ready-accent/80",
    },
  },
});

type BoardColumnProps = Omit<ComponentProps<typeof Card>, "children"> &
  VariantProps<typeof boardColumnVariants> & {
    column: BoardColumnId;
    children?: ReactNode;
  };

/** Kanban column derived from official shadcn/ui `Card`. */
function BoardColumn({ className, column, children, ...props }: BoardColumnProps) {
  return (
    <Card
      data-slot="board-column"
      data-testid={boardColumnTestId(column)}
      className={cn(
        "flex flex-col gap-4 border-border/50 bg-card px-4 py-4 shadow-sm",
        boardColumnVariants({ column }),
        className,
      )}
      {...props}
    >
      {children}
    </Card>
  );
}

export { BoardColumn, boardColumnVariants };
