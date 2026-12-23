import { cva, type VariantProps } from "class-variance-authority";
import type { HTMLAttributes } from "react";
import type { CardStatus } from "@/domain/board/cardStatus";
import { cn } from "@/presentation/lib/cn";

const statusPillVariants = cva(
  "inline-flex items-center rounded-full border px-2.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide",
  {
    variants: {
      status: {
        backlog: [
          "border-[var(--color-border-subtle)]",
          "bg-[linear-gradient(135deg,var(--color-state-waiting-from),var(--color-surface-2))]",
          "text-[var(--color-text-secondary)]",
        ],
        in_progress: [
          "border-color-mix(in oklch, var(--color-accent) 35%, transparent)",
          "bg-[linear-gradient(135deg,var(--color-state-working-from),var(--color-surface-2))]",
          "text-[var(--color-text-primary)]",
        ],
        blocked: [
          "border-color-mix(in oklch, var(--color-destructive) 35%, transparent)",
          "bg-[linear-gradient(135deg,var(--color-state-error-from),var(--color-surface-2))]",
          "text-[var(--color-destructive)]",
        ],
        done: [
          "border-color-mix(in oklch, var(--color-state-success-from) 80%, transparent)",
          "bg-[linear-gradient(135deg,var(--color-state-success-from),var(--color-surface-2))]",
          "text-emerald-700 dark:text-emerald-300",
          "opacity-90",
        ],
      },
      density: {
        default: "px-2.5 py-0.5",
        compact: "px-1.5 py-0.5 text-[9px]",
      },
    },
    defaultVariants: {
      density: "default",
    },
  },
);

type StatusPillProps = HTMLAttributes<HTMLSpanElement> &
  VariantProps<typeof statusPillVariants> & {
    status: CardStatus;
  };

export function StatusPill({ className, status, density, ...props }: StatusPillProps) {
  return <span className={cn(statusPillVariants({ status, density }), className)} {...props} />;
}

export const boardColumnClass = cva("flex min-h-[12rem] flex-col gap-2 rounded-xl border p-3", {
  variants: {
    status: {
      backlog: "border-t-[3px] border-t-[var(--color-border-subtle)]",
      in_progress:
        "border-t-[3px] border-t-[color-mix(in_oklch,var(--color-accent)_70%,transparent)]",
      blocked: "border-t-[3px] border-t-[var(--color-destructive)]",
      done: "border-t-[3px] border-t-emerald-500/70",
    },
  },
});

export const boardCardClass = cva(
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
