import { cva, type VariantProps } from "class-variance-authority";
import { motion } from "motion/react";
import type { ComponentProps, ReactNode } from "react";
import type { CardStatus } from "@/domain/board/cardStatus";
import { Card } from "@/presentation/components/ui/card";
import { cn } from "@/presentation/lib/cn";

const boardCardVariants = cva("gap-3 py-3 shadow-sm transition-shadow hover:shadow-md", {
  variants: {
    status: {
      backlog: "",
      in_progress: "border-l-[3px] border-l-primary/80",
      staging: "border-l-[3px] border-l-board-staging-accent",
      blocked: "border-l-[3px] border-l-destructive",
      done: "border-l-[3px] border-l-emerald-500/70 opacity-90",
    },
  },
});

type BoardCardProps = ComponentProps<"div"> &
  VariantProps<typeof boardCardVariants> & {
    status: CardStatus;
    children?: ReactNode;
  };

/** Kanban card composed from official shadcn/ui `Card` with motion. */
function BoardCard({ className, status, children, ...props }: BoardCardProps) {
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
        className={cn(boardCardVariants({ status }), className)}
        {...props}
      >
        {children}
      </Card>
    </motion.article>
  );
}

export { BoardCard, boardCardVariants };
