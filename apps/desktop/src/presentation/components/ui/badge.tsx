import { cva, type VariantProps } from "class-variance-authority";
import type { HTMLAttributes } from "react";
import { cn } from "@/presentation/lib/cn";

const badgeVariants = cva(
  "inline-flex w-fit shrink-0 items-center rounded-md border px-2 py-0.5 text-[10px] font-medium uppercase tracking-wide transition-colors duration-[var(--duration-motion-fast)]",
  {
    variants: {
      variant: {
        default:
          "border-transparent bg-[var(--color-accent-muted)] text-[var(--color-text-primary)]",
        outline: "border-[var(--color-border-subtle)] text-[var(--color-text-secondary)]",
        success:
          "border-transparent bg-[var(--color-state-success-from)] text-emerald-700 dark:text-emerald-300",
        muted: "border-transparent bg-[var(--color-surface-2)] text-[var(--color-text-muted)]",
        destructive:
          "border-transparent bg-[var(--color-destructive-muted)] text-[var(--color-destructive)]",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  },
);

type BadgeProps = HTMLAttributes<HTMLSpanElement> & VariantProps<typeof badgeVariants>;

function Badge({ className, variant, ...props }: BadgeProps) {
  return <span className={cn(badgeVariants({ variant }), className)} {...props} />;
}

export { Badge, badgeVariants };
