import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps, ReactNode } from "react";
import {
  type BoardColumn as BoardColumnId,
  boardColumnLegacyTestId,
  boardColumnTestId,
} from "@/domain/board/boardColumn";
import type { CardStatus } from "@/domain/board/cardStatus";
import { Card } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

const boardColumnVariants = cva("min-h-48 gap-2", {
  variants: {
    column: {
      agent: "border-t-[3px] border-t-primary/70",
      you: "border-t-[3px] border-t-destructive/80",
      waiting: "border-t-[3px] border-t-border",
      homolog: "border-t-[3px] border-t-board-staging-accent",
      done: "border-t-[3px] border-t-project-ready-accent/80",
    },
  },
});

type BoardColumnProps = Omit<ComponentProps<typeof Card>, "children"> &
  VariantProps<typeof boardColumnVariants> & {
    column?: BoardColumnId;
    /** Legacy card-status styling when `column` is omitted. */
    status?: CardStatus;
    children?: ReactNode;
  };

function statusToColumn(status: CardStatus): BoardColumnId {
  switch (status) {
    case "with_agent":
      return "agent";
    case "with_you":
      return "you";
    case "waiting":
      return "waiting";
    case "staging":
      return "homolog";
    case "done":
      return "done";
  }
}

/** Kanban column derived from official shadcn/ui `Card`. */
function BoardColumn({ className, column, status, children, ...props }: BoardColumnProps) {
  const resolvedColumn = column ?? (status ? statusToColumn(status) : "waiting");

  return (
    <Card
      data-slot="board-column"
      data-testid={boardColumnLegacyTestId(resolvedColumn)}
      className={cn(
        "flex flex-col gap-4 border-border/50 bg-card px-4 py-4 shadow-sm",
        boardColumnVariants({ column: resolvedColumn }),
        className,
      )}
      {...props}
    >
      <span className="sr-only" data-testid={boardColumnTestId(resolvedColumn)} aria-hidden />
      {children}
    </Card>
  );
}

export { BoardColumn, boardColumnVariants };
