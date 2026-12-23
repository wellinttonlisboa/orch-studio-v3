import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import type { CardStatus } from "@/domain/board/cardStatus";
import { cn } from "@/presentation/lib/cn";

const boardColumnVariants = cva(
  "flex min-h-[12rem] flex-col gap-2 rounded-xl border border-[var(--color-border-hairline)] p-3 bg-[linear-gradient(165deg,color-mix(in_oklch,var(--color-surface-2)_92%,var(--color-accent-muted)),var(--color-surface-1))]",
  {
    variants: {
      status: {
        backlog: "border-t-[3px] border-t-[var(--color-border-subtle)]",
        in_progress:
          "border-t-[3px] border-t-[color-mix(in_oklch,var(--color-accent)_70%,transparent)]",
        blocked: "border-t-[3px] border-t-[var(--color-destructive)]",
        done: "border-t-[3px] border-t-emerald-500/70",
      },
    },
  },
);

type BoardColumnProps = ComponentProps<"section"> &
  VariantProps<typeof boardColumnVariants> & {
    status: CardStatus;
  };

function BoardColumn({ className, status, ...props }: BoardColumnProps) {
  return (
    <section
      data-slot="board-column"
      className={cn(boardColumnVariants({ status }), className)}
      {...props}
    />
  );
}

export { BoardColumn, boardColumnVariants };
