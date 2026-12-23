import { cva, type VariantProps } from "class-variance-authority";
import { type HTMLMotionProps, motion } from "motion/react";
import type { CardStatus } from "@/domain/board/cardStatus";
import { cn } from "@/presentation/lib/cn";

const boardCardVariants = cva(
  "rounded-lg border border-[var(--color-border-hairline)] p-3 bg-[linear-gradient(180deg,color-mix(in_oklch,var(--color-surface-elevated)_70%,transparent),var(--color-surface-2))] transition-[transform,box-shadow] duration-[var(--duration-motion-normal)] hover:shadow-md",
  {
    variants: {
      status: {
        backlog: "",
        in_progress:
          "border-l-[3px] border-l-[color-mix(in_oklch,var(--color-accent)_75%,transparent)]",
        blocked: "border-l-[3px] border-l-[var(--color-destructive)]",
        done: "border-l-[3px] border-l-emerald-500/70 opacity-90",
      },
    },
  },
);

type BoardCardProps = HTMLMotionProps<"article"> &
  VariantProps<typeof boardCardVariants> & {
    status: CardStatus;
  };

function BoardCard({ className, status, ...props }: BoardCardProps) {
  return (
    <motion.article
      data-slot="board-card"
      layout
      initial={{ opacity: 0, y: 6 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, scale: 0.98 }}
      transition={{ duration: 0.2 }}
      className={cn(boardCardVariants({ status }), className)}
      {...props}
    />
  );
}

export { BoardCard, boardCardVariants };
