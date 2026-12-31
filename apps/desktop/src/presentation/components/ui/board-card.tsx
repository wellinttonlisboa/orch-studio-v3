import { cva, type VariantProps } from "class-variance-authority";
import { motion } from "motion/react";
import type { ComponentProps, ReactNode } from "react";
import type { BoardColumn } from "@/domain/board/boardColumn";
import { Card } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

const boardCardVariants = cva("gap-3 py-3 shadow-sm transition-shadow hover:shadow-md", {
  variants: {
    column: {
      needs_you: "border-l-[3px] border-l-destructive",
      working: "border-l-[3px] border-l-primary/80",
      waiting: "",
      in_review: "border-l-[3px] border-l-board-staging-accent",
      done: "border-l-[3px] border-l-project-ready-accent/70 opacity-90",
    },
  },
});

type BoardCardProps = ComponentProps<"div"> &
  VariantProps<typeof boardCardVariants> & {
    column: BoardColumn;
    children?: ReactNode;
  };

/** Kanban card composed from official shadcn/ui `Card` with motion. */
function BoardCard({ className, column, children, ...props }: BoardCardProps) {
  return (
    <motion.article
      layout
      initial={{ opacity: 0, y: 6 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, scale: 0.98 }}
      transition={{ duration: 0.2 }}
    >
      <Card
        data-slot="board-card"
        className={cn(boardCardVariants({ column }), className)}
        {...props}
      >
        {children}
      </Card>
    </motion.article>
  );
}

export { BoardCard, boardCardVariants };
